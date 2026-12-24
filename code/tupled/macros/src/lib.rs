//! The `#[overloads]` attribute of the [`tupled`](https://docs.rs/tupled) crate.
//!
//! Depend on `tupled`, which re-exports the attribute, and not on this crate: it is
//! an implementation detail, and its version is tied to that of `tupled`.
//!
//! The macro is written with the compiler's own `proc_macro` crate only, so it adds
//! no dependencies to a build.

use proc_macro::{
    Delimiter, Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree,
};

/// An error message and the tokens it is about.
type Error = (String, Span);

// ---------------------------------------------------------------------------------
// #[overloads]
// ---------------------------------------------------------------------------------

// ANCHOR: overloads_doc
/// Overload the methods of an inherent `impl` block by their arguments.
///
/// Methods with the same name become clauses of one method, which takes its
/// arguments as a tuple:
///
/// ```
/// use tupled::{call, overloads};
///
/// struct Shape {
///     w: f64,
///     h: f64,
/// }
///
/// #[overloads]
/// impl Shape {
///     /// A square.
///     pub fn new(side: f64) -> Self {
///         Shape { w: side, h: side }
///     }
///     /// A rectangle.
///     pub fn new(w: f64, h: f64) -> Self {
///         Shape { w, h }
///     }
///     pub fn scale(&mut self, k: f64) {
///         self.scale((k, k));
///     }
///     pub fn scale(&mut self, kw: f64, kh: f64) {
///         self.w *= kw;
///         self.h *= kh;
///     }
///     pub fn area(&self) -> f64 {
///         self.w * self.h
///     }
/// }
///
/// let mut shape = Shape::new((1.0, 2.0));
/// shape.scale((3.0,));
/// call!(shape.scale(2.0, 0.5)); // the same, with the parentheses added for you
/// assert_eq!(shape.area(), 18.0);
/// ```
///
/// A method whose name appears once is left alone. The documentation of the clauses
/// is collected on the overloaded method. `#[cfg(..)]` works on a clause, as long
/// as one clause of the name remains. `#[must_use]` on one clause applies to all.
///
/// # Limitations
///
/// - All clauses of a name have the same receiver: `&self`, `&mut self`, `self`, or
///   none.
/// - A clause cannot be `const`, `async`, `unsafe` or `extern`, and it cannot
///   return a borrow of `self` or of its arguments.
/// - Clauses may be generic, as long as no two of them can accept the same tuple.
/// - The generated items are named after the type and the method. Two `impl` blocks
///   for `Stack<u8>` and `Stack<u16>` in one module cannot overload the same name.
// ANCHOR_END: overloads_doc
#[proc_macro_attribute]
pub fn overloads(attr: TokenStream, item: TokenStream) -> TokenStream {
    if let Some(t) = attr.into_iter().next() {
        return compile_error("#[overloads] takes no arguments", t.span());
    }
    match expand(item) {
        Ok(ts) => ts,
        Err((msg, span)) => compile_error(&msg, span),
    }
}

/// One method of the impl block, taken apart.
struct Method {
    /// Attributes, including doc comments.
    attrs: Vec<TokenTree>,
    vis: Vec<TokenTree>,
    /// `const`, `async`, `unsafe`, `extern "C"`: allowed only on methods that
    /// are not overloaded.
    qualifiers: Vec<TokenTree>,
    name: Ident,
    /// The contents of `<...>` after the name.
    generics: Vec<TokenTree>,
    receiver: Option<Vec<TokenTree>>,
    /// `(pattern, type)` for every argument after the receiver.
    params: Vec<(Vec<TokenTree>, Vec<TokenTree>)>,
    ret: Option<Vec<TokenTree>>,
    /// The predicates after `where`.
    where_clause: Vec<TokenTree>,
    body: Group,
    /// The original tokens, emitted unchanged when the name is not overloaded.
    original: Vec<TokenTree>,
}

// A `Method` is much larger than a token list, but there are only a few items.
#[allow(clippy::large_enum_variant)]
enum ImplItem {
    Method(Method),
    Other(Vec<TokenTree>),
}

/// The impl block that the methods come from.
struct Target<'a> {
    /// The contents of `<...>` after `impl`.
    generics: &'a [TokenTree],
    self_ty: &'a [TokenTree],
    /// The predicates after `where`.
    predicates: &'a [TokenTree],
}

// ANCHOR: expand
fn expand(item: TokenStream) -> Result<TokenStream, Error> {
    let tokens: Vec<TokenTree> = item.into_iter().collect();
    let mut cursor = Cursor::new(&tokens);
    // Outer attributes of the impl block (those after #[overloads]).
    let outer_attrs = cursor.attributes()?;
    let not_an_impl = "#[overloads] goes on an inherent `impl` block";
    match cursor.next() {
        Some(TokenTree::Ident(id)) if id.to_string() == "impl" => {}
        Some(t) => return Err((not_an_impl.into(), t.span())),
        None => return Err(err_here(not_an_impl)),
    }
    let impl_generics = cursor.generics()?;
    // What is left is the type, then the body of the block.
    let (body, self_ty) = match cursor.as_slice().split_last() {
        Some((TokenTree::Group(g), self_ty)) if g.delimiter() == Delimiter::Brace => {
            (g, self_ty)
        }
        Some((t, _)) => {
            return Err(("expected the body of the impl block".into(), t.span()));
        }
        None => return Err(err_here("expected the body of the impl block")),
    };
    // `impl Type where ..`: the predicates go on every generated impl too.
    let where_at = self_ty
        .iter()
        .position(|t| is_ident(Some(t), "where"))
        .unwrap_or(self_ty.len());
    let (self_ty, impl_where) = self_ty.split_at(where_at);
    if let Some(t) = self_ty.iter().find(|t| is_ident(Some(t), "for")) {
        let msg = "#[overloads] works on inherent impls, not trait impls";
        return Err((msg.into(), t.span()));
    }
    let target = Target {
        generics: &impl_generics,
        self_ty,
        predicates: impl_where.get(1..).unwrap_or_default(),
    };
    let type_name = self_ty
        .iter()
        .take_while(|t| !is_punct(Some(t), '<'))
        .filter_map(|t| match t {
            TokenTree::Ident(id) => Some(id.to_string()),
            _ => None,
        })
        .last()
        .ok_or_else(|| ("cannot find the name of the type".to_string(), body.span()))?;

    let items = split_items(body.stream().into_iter().collect())?;
    // The clauses of a method name, in order.
    let clauses_of = |name: &Ident| -> Vec<&Method> {
        let name = name.to_string();
        items
            .iter()
            .filter_map(|item| match item {
                ImplItem::Method(m) if m.name.to_string() == name => Some(m),
                _ => None,
            })
            .collect()
    };

    let mut traits = TokenStream::new();
    let mut inherent = TokenStream::new();
    for item in &items {
        let m = match item {
            ImplItem::Other(tokens) => {
                inherent.extend(tokens.iter().cloned());
                continue;
            }
            ImplItem::Method(m) => m,
        };
        match clauses_of(&m.name).as_slice() {
            // A name that appears once is left alone.
            [_] => inherent.extend(m.original.iter().cloned()),
            // An overloaded name: the whole set goes where its first clause was.
            clauses @ [first, ..] if std::ptr::eq(*first, m) => {
                let trait_name = format!("__overload_{type_name}_{}", m.name);
                let (decl, wrapper) = overload_set(&trait_name, &target, clauses)?;
                traits.extend(decl);
                inherent.extend(wrapper);
            }
            // A later clause, already emitted with the first.
            _ => {}
        }
    }

    let mut out = traits;
    out.extend(outer_attrs);
    out.extend(code("impl"));
    if !impl_generics.is_empty() {
        out.extend(angle(impl_generics));
    }
    out.extend(stream(self_ty));
    out.extend(stream(impl_where));
    out.extend(brace(inherent));
    Ok(out)
}
// ANCHOR_END: expand

// ANCHOR: overload_set
/// The hidden trait, its impls (one per clause) and the generic wrapper method.
fn overload_set(
    trait_name: &str,
    target: &Target<'_>,
    clauses: &[&Method],
) -> Result<(TokenStream, TokenStream), Error> {
    let first = clauses[0];
    for c in clauses {
        if let Some(q) = c.qualifiers.first() {
            let msg =
                "overloaded methods cannot be `const`, `async`, `unsafe` or `extern`";
            return Err((msg.into(), q.span()));
        }
        if flat(c.receiver.as_deref()) != flat(first.receiver.as_deref()) {
            let msg = format!(
                "all overloads of `{}` must have the same receiver (`{}` here, `{}` \
                 in the first)",
                first.name,
                flat(c.receiver.as_deref()),
                flat(first.receiver.as_deref())
            );
            return Err((msg, c.name.span()));
        }
        check_types(c)?;
    }
    let receiver = |args: TokenStream| -> TokenStream {
        let mut ts = TokenStream::new();
        if let Some(r) = &first.receiver {
            ts.extend(stream(r));
            ts.extend(code(","));
        }
        ts.extend(args);
        ts
    };

    // The trait: `pub trait __overload_T_m<Args> { type Output; fn __call(..); }`
    let mut decl = code(&format!(
        "#[doc(hidden)] #[allow(non_camel_case_types)] \
         #[diagnostic::on_unimplemented( \
             message = \"no overload of `{name}` takes the arguments `{{Args}}`\", \
             label = \"no overload of `{name}` takes these arguments\", \
             note = \"the arguments of an overloaded method are one tuple: \
                     `{name}((a, b))`, or `call!` around `{name}(a, b)`\" \
         )] pub trait",
        name = first.name
    ));
    decl.extend(code(trait_name));
    let mut trait_body = code("type Output; fn __call");
    trait_body.extend(paren(receiver(code("args: Args"))));
    trait_body.extend(code("-> Self::Output;"));
    decl.extend(code("<Args>"));
    decl.extend(brace(trait_body));

    // One impl per clause. Its header is reported at the name of the method, so
    // that two clauses in conflict are what an E0119 points at.
    let mut docs = Vec::new();
    let mut must_use = TokenStream::new();
    for c in clauses {
        let at_name = |ts: TokenStream| located_at(ts, c.name.span());
        let args_ty = paren(trailing_comma(join(
            c.params.iter().map(|(_, t)| stream(t)),
        )));
        let pats = paren(trailing_comma(join(
            c.params.iter().map(|(p, _)| stream(p)),
        )));
        let output = c.ret.as_deref().map_or_else(|| code("()"), stream);
        let generics = join(
            [stream(target.generics), stream(&c.generics)]
                .into_iter()
                .map(without_trailing_comma)
                .filter(|g| !g.is_empty()),
        );
        let predicates = join(
            [stream(target.predicates), stream(&c.where_clause)]
                .into_iter()
                .map(without_trailing_comma)
                .filter(|p| !p.is_empty()),
        );
        let attrs = SortedAttributes::new(&c.attrs);

        decl.extend(attrs.cfg);
        decl.extend(at_name(code("impl")));
        if !generics.is_empty() {
            decl.extend(angle(generics));
        }
        decl.extend(at_name(code(trait_name)));
        decl.extend(angle(args_ty.clone()));
        decl.extend(at_name(code("for")));
        decl.extend(at_name(stream(target.self_ty)));
        if !predicates.is_empty() {
            decl.extend(code("where"));
            decl.extend(predicates);
        }
        let mut body = code("type Output =");
        body.extend(output.clone());
        body.extend(code(";"));
        body.extend(attrs.other);
        body.extend(code("fn __call"));
        docs.push((clause_heading(c), attrs.doc));
        if must_use.is_empty() {
            must_use = attrs.must_use;
        }
        let mut arg = pats;
        arg.extend(code(":"));
        arg.extend(args_ty);
        body.extend(paren(receiver(arg)));
        body.extend(code("->"));
        body.extend(output);
        body.extend([TokenTree::Group(c.body.clone())]);
        decl.extend(brace(body));
    }

    // The wrapper: `fn m<Args>(self, args: Args) -> <Self as Trait<Args>>::Output`.
    let mut wrapper =
        doc_line(" Overloaded: takes the arguments of one clause as a tuple.");
    for (heading, doc) in docs {
        wrapper.extend(doc_line(""));
        wrapper.extend(doc_line(&heading));
        wrapper.extend(doc_line(""));
        wrapper.extend(doc);
    }
    wrapper.extend(must_use);
    wrapper.extend(stream(&first.vis));
    wrapper.extend(code("fn"));
    wrapper.extend([TokenTree::Ident(first.name.clone())]);
    wrapper.extend(code("<__Args>"));
    wrapper.extend(paren(receiver(code("args: __Args"))));
    let projection = format!("<Self as {trait_name}<__Args>>");
    wrapper.extend(code(&format!(
        "-> {projection}::Output where Self: {trait_name}<__Args>"
    )));
    let call = if first.receiver.is_some() {
        "(self, args)"
    } else {
        "(args)"
    };
    wrapper.extend(brace(code(&format!("{projection}::__call{call}"))));
    Ok((decl, wrapper))
}
// ANCHOR_END: overload_set

/// The attributes of a clause, by where they belong.
#[derive(Default)]
struct SortedAttributes {
    /// `#[cfg(..)]`: on the impl of the clause.
    cfg: TokenStream,
    /// Documentation: on the overloaded method.
    doc: TokenStream,
    /// `#[must_use]`: on the overloaded method too, once.
    must_use: TokenStream,
    /// Everything else: on the function that runs the clause.
    other: TokenStream,
}

impl SortedAttributes {
    /// `attrs` is a sequence of `#` and `[...]` tokens.
    fn new(attrs: &[TokenTree]) -> Self {
        let mut sorted = SortedAttributes::default();
        for attr in attrs.chunks(2) {
            let name = match attr {
                [_, TokenTree::Group(g)] => g.stream().into_iter().next(),
                _ => None,
            };
            let name = match name {
                Some(TokenTree::Ident(id)) => id.to_string(),
                _ => String::new(),
            };
            let kind = match name.as_str() {
                "cfg" => &mut sorted.cfg,
                "doc" => &mut sorted.doc,
                "must_use" => &mut sorted.must_use,
                _ => &mut sorted.other,
            };
            kind.extend(stream(attr));
        }
        sorted
    }
}

/// `` **`scale(k: f64) -> f64`** ``, the title of a clause in the documentation.
fn clause_heading(c: &Method) -> String {
    let params: Vec<String> = c
        .params
        .iter()
        .map(|(pattern, ty)| format!("{}: {}", stream(pattern), stream(ty)))
        .collect();
    let ret = c
        .ret
        .as_deref()
        .map_or_else(String::new, |ty| format!(" -> {}", stream(ty)));
    format!(" **`{}({}){ret}`**", c.name, params.join(", "))
}

/// `#[doc = "text"]`
fn doc_line(text: &str) -> TokenStream {
    let mut doc = code("doc =");
    doc.extend([TokenTree::Literal(Literal::string(text))]);
    let mut attr = code("#");
    attr.extend([TokenTree::Group(Group::new(Delimiter::Bracket, doc))]);
    attr
}

// ANCHOR: check_types
/// Reject what is legal in a method and not in the generated impl, with a message
/// about the method instead of an error about the impl.
fn check_types(c: &Method) -> Result<(), Error> {
    let find = |ty: &[TokenTree], word| ty.iter().position(|t| is_ident(Some(t), word));
    for (_, ty) in &c.params {
        if let Some(at) = find(ty, "impl") {
            let msg = "an overloaded method cannot take an `impl Trait` argument: use a \
                       generic parameter";
            return Err((msg.into(), ty[at].span()));
        }
    }
    let Some(ret) = &c.ret else { return Ok(()) };
    if let Some(at) = find(ret, "impl") {
        let msg =
            "an overloaded method cannot return `impl Trait`: name the type, or box it";
        return Err((msg.into(), ret[at].span()));
    }
    // Look only at types that are not functions, whose elided lifetimes are fine.
    let has_function = ["fn", "Fn", "FnMut", "FnOnce"]
        .iter()
        .any(|word| find(ret, word).is_some());
    let borrow = (0..ret.len())
        .find(|&i| is_punct(ret.get(i), '&') && !is_punct(ret.get(i + 1), '\''));
    match borrow {
        Some(at) if !has_function => {
            let msg = "an overloaded method cannot return a borrow of its arguments: return \
                       an owned value, or name a lifetime of the impl block";
            Err((msg.into(), ret[at].span()))
        }
        _ => Ok(()),
    }
}
// ANCHOR_END: check_types

/// Split the contents of the impl block into methods and other items.
fn split_items(tokens: Vec<TokenTree>) -> Result<Vec<ImplItem>, Error> {
    let is_brace = |t: &TokenTree| matches!(t, TokenTree::Group(g) if g.delimiter() == Delimiter::Brace);
    let mut items = Vec::new();
    let mut current: Vec<TokenTree> = Vec::new();
    let mut seen_fn = false;
    for t in tokens {
        // A method ends with its body; any other item with `;` or a block.
        let ends_fn = seen_fn && is_brace(&t);
        let ends_other = !seen_fn && (is_punct(Some(&t), ';') || is_brace(&t));
        seen_fn |= is_ident(Some(&t), "fn");
        current.push(t);
        if ends_fn {
            items.push(ImplItem::Method(parse_method(std::mem::take(
                &mut current,
            ))?));
            seen_fn = false;
        } else if ends_other {
            items.push(ImplItem::Other(std::mem::take(&mut current)));
        }
    }
    if !current.is_empty() {
        items.push(ImplItem::Other(current));
    }
    Ok(items)
}

fn parse_method(tokens: Vec<TokenTree>) -> Result<Method, Error> {
    let mut cursor = Cursor::new(&tokens);
    let attrs = cursor.attributes()?;
    let mut vis = Vec::new();
    if let Some(public) = cursor.eat_ident("pub") {
        vis.push(public.clone());
        // `pub(crate)`, `pub(super)`, ...
        match cursor.peek() {
            Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis => {
                vis.extend(cursor.next().cloned());
            }
            _ => {}
        }
    }
    let mut qualifiers = Vec::new();
    while cursor.eat_ident("fn").is_none() {
        let qualifier = cursor.next().ok_or_else(|| err_here("expected `fn`"))?;
        qualifiers.push(qualifier.clone());
    }
    let name = match cursor.next() {
        Some(TokenTree::Ident(id)) => id.clone(),
        Some(t) => return Err(("expected the name of the method".into(), t.span())),
        None => return Err(err_here("expected the name of the method")),
    };
    let generics = cursor.generics()?;
    let args = match cursor.next() {
        Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis => g,
        Some(t) => return Err(("expected the argument list".into(), t.span())),
        None => return Err(err_here("expected the argument list")),
    };
    // What is left: `-> Type` and `where predicates`, both optional, then the body.
    let Some((TokenTree::Group(body), signature)) = cursor.as_slice().split_last()
    else {
        return Err(("expected the body of the method".into(), name.span()));
    };
    let where_at = signature
        .iter()
        .position(|t| is_ident(Some(t), "where"))
        .unwrap_or(signature.len());
    let (ret, where_clause) = signature.split_at(where_at);
    let ret = match ret {
        [dash, gt, ty @ ..] if is_punct(Some(dash), '-') && is_punct(Some(gt), '>') => {
            Some(ty.to_vec())
        }
        _ => None,
    };
    // Without the keyword `where` itself.
    let where_clause = where_clause.get(1..).unwrap_or_default().to_vec();

    let mut params = split_top_level(args.stream().into_iter().collect(), ',')
        .into_iter()
        .filter(|param| !param.is_empty())
        .peekable();
    let receiver =
        params.next_if(|first| first.iter().any(|t| is_ident(Some(t), "self")));
    let params = params
        .map(|param| -> Result<_, Error> {
            let colon = single_colon(&param).ok_or_else(|| {
                ("expected `pattern: Type`".to_string(), param[0].span())
            })?;
            Ok((param[..colon].to_vec(), param[colon + 1..].to_vec()))
        })
        .collect::<Result<_, Error>>()?;
    Ok(Method {
        attrs,
        vis,
        qualifiers,
        name,
        generics,
        receiver,
        params,
        ret,
        where_clause,
        body: body.clone(),
        original: tokens,
    })
}

// ---------------------------------------------------------------------------------
// Token helpers
// ---------------------------------------------------------------------------------

/// A read position in a list of tokens. The parsers above consume tokens from
/// the front, often after looking at the next one.
struct Cursor<'a> {
    rest: &'a [TokenTree],
}

impl<'a> Iterator for Cursor<'a> {
    type Item = &'a TokenTree;

    fn next(&mut self) -> Option<&'a TokenTree> {
        let (first, rest) = self.rest.split_first()?;
        self.rest = rest;
        Some(first)
    }
}

impl<'a> Cursor<'a> {
    fn new(tokens: &'a [TokenTree]) -> Self {
        Cursor { rest: tokens }
    }

    /// The tokens not consumed yet.
    fn as_slice(&self) -> &'a [TokenTree] {
        self.rest
    }

    fn peek(&self) -> Option<&'a TokenTree> {
        self.rest.first()
    }

    /// Consume the next token if it is the punctuation `c`.
    fn eat_punct(&mut self, c: char) -> Option<&'a TokenTree> {
        if is_punct(self.peek(), c) {
            self.next()
        } else {
            None
        }
    }

    /// Consume the next token if it is the identifier (or keyword) `word`.
    fn eat_ident(&mut self, word: &str) -> Option<&'a TokenTree> {
        if is_ident(self.peek(), word) {
            self.next()
        } else {
            None
        }
    }

    /// Consume `#[...]` and `#![...]` attributes, and return their tokens.
    fn attributes(&mut self) -> Result<Vec<TokenTree>, Error> {
        let mut attrs = Vec::new();
        while let Some(hash) = self.eat_punct('#') {
            attrs.push(hash.clone());
            attrs.extend(self.eat_punct('!').cloned());
            let group = self.next().ok_or_else(|| err_here("bad attribute"))?;
            attrs.push(group.clone());
        }
        Ok(attrs)
    }

    /// Consume `<...>` if it comes next, and return what is inside.
    fn generics(&mut self) -> Result<Vec<TokenTree>, Error> {
        if !is_punct(self.peek(), '<') {
            return Ok(Vec::new());
        }
        let close = matching_angle(self.rest)?;
        let inner = self.rest[1..close].to_vec();
        self.rest = &self.rest[close + 1..];
        Ok(inner)
    }
}

/// Join token streams with commas.
fn join(items: impl IntoIterator<Item = TokenStream>) -> TokenStream {
    let mut items = items.into_iter();
    let mut out = items.next().unwrap_or_default();
    for item in items {
        out.extend([TokenTree::Punct(Punct::new(',', Spacing::Alone))]);
        out.extend(item);
    }
    out
}

/// `compile_error!("msg");`, reported at `span`.
fn compile_error(msg: &str, span: Span) -> TokenStream {
    let mut lit = Literal::string(msg);
    lit.set_span(span);
    [
        TokenTree::Ident(Ident::new("compile_error", span)),
        TokenTree::Punct(Punct::new('!', Spacing::Alone)),
        TokenTree::Group(Group::new(
            Delimiter::Parenthesis,
            TokenTree::Literal(lit).into(),
        )),
        TokenTree::Punct(Punct::new(';', Spacing::Alone)),
    ]
    .into_iter()
    .map(|mut token| {
        token.set_span(span);
        token
    })
    .collect()
}

/// Split at `sep` outside of `<...>` (groups are single tokens already).
fn split_top_level(tokens: Vec<TokenTree>, sep: char) -> Vec<Vec<TokenTree>> {
    let mut out = Vec::new();
    let mut current = Vec::new();
    let mut depth = 0usize;
    let mut after_dash = false;
    for t in tokens {
        if let TokenTree::Punct(p) = &t {
            match p.as_char() {
                '<' => depth += 1,
                '>' if !after_dash => depth = depth.saturating_sub(1),
                c if c == sep && depth == 0 => {
                    out.push(std::mem::take(&mut current));
                    after_dash = false;
                    continue;
                }
                _ => {}
            }
        }
        after_dash = is_arrow_dash(&t);
        current.push(t);
    }
    // A trailing separator does not start an empty last segment; an empty
    // input is one empty segment.
    if !current.is_empty() || out.is_empty() {
        out.push(current);
    }
    out
}

/// The index of the `>` that closes the `<` that `tokens` starts with.
fn matching_angle(tokens: &[TokenTree]) -> Result<usize, Error> {
    let mut depth = 0usize;
    let mut after_dash = false;
    for (k, t) in tokens.iter().enumerate() {
        if let TokenTree::Punct(p) = t {
            match p.as_char() {
                '<' => depth += 1,
                '>' if !after_dash => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(k);
                    }
                }
                _ => {}
            }
        }
        after_dash = is_arrow_dash(t);
    }
    Err(("unclosed `<`".into(), tokens[0].span()))
}

/// The index of the first `:` that is not part of a `::`.
fn single_colon(tokens: &[TokenTree]) -> Option<usize> {
    let mut after_joint_colon = false;
    tokens.iter().position(|t| {
        let (colon, joint) = match t {
            TokenTree::Punct(p) => (p.as_char() == ':', p.spacing() == Spacing::Joint),
            _ => (false, false),
        };
        let single = colon && !joint && !after_joint_colon;
        after_joint_colon = colon && joint;
        single
    })
}

/// The `-` of `->`: a `>` right after it closes no angle bracket.
fn is_arrow_dash(t: &TokenTree) -> bool {
    matches!(t, TokenTree::Punct(p) if p.as_char() == '-' && p.spacing() == Spacing::Joint)
}

fn is_punct(t: Option<&TokenTree>, c: char) -> bool {
    matches!(t, Some(TokenTree::Punct(p)) if p.as_char() == c)
}

fn is_ident(t: Option<&TokenTree>, word: &str) -> bool {
    matches!(t, Some(TokenTree::Ident(id)) if id.to_string() == word)
}

fn err_here(msg: &str) -> Error {
    (msg.to_string(), Span::call_site())
}

/// Tokens written as source text (for the fixed parts of the expansion).
fn code(src: &str) -> TokenStream {
    src.parse().expect("valid tokens")
}

fn stream(tokens: &[TokenTree]) -> TokenStream {
    tokens.iter().cloned().collect()
}

/// The same tokens, reported at `span`. They all get the same kind of span: the
/// compiler can only point at a place smaller than the whole macro call if the first
/// and the last token of what it reports agree on it.
fn located_at(tokens: TokenStream, span: Span) -> TokenStream {
    let span = Span::call_site().located_at(span);
    tokens
        .into_iter()
        .map(|mut t| {
            t.set_span(span);
            t
        })
        .collect()
}

/// The tokens of a receiver without spaces, for comparing receivers.
fn flat(tokens: Option<&[TokenTree]>) -> String {
    let mut out = String::new();
    let mut after_word = false;
    for t in tokens.unwrap_or_default() {
        // Two words in a row, as in `mut self`, keep the space between them.
        let word = matches!(t, TokenTree::Ident(_));
        if after_word && word {
            out.push(' ');
        }
        out.push_str(&t.to_string());
        after_word = word;
    }
    out
}

fn paren(inner: TokenStream) -> TokenStream {
    TokenTree::Group(Group::new(Delimiter::Parenthesis, inner)).into()
}

fn brace(inner: TokenStream) -> TokenStream {
    TokenTree::Group(Group::new(Delimiter::Brace, inner)).into()
}

/// `< inner >`
fn angle(inner: impl IntoIterator<Item = TokenTree>) -> TokenStream {
    let mut out = code("<");
    out.extend(inner);
    out.extend(code(">"));
    out
}

/// Add a trailing comma to a non-empty list, so that `(T)` becomes the tuple `(T,)`.
fn trailing_comma(mut list: TokenStream) -> TokenStream {
    if !list.is_empty() {
        list.extend(code(","));
    }
    list
}

/// Drop the comma that a list may end with, so that another list can follow.
fn without_trailing_comma(list: TokenStream) -> TokenStream {
    let mut tokens: Vec<TokenTree> = list.into_iter().collect();
    if is_punct(tokens.last(), ',') {
        tokens.pop();
    }
    tokens.into_iter().collect()
}
