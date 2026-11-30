//! Procedural macros for *Overloading Without Overloads*.
//!
//! Three macros, written with nothing but the compiler's `proc_macro` crate:
//!
//! - `all_tuples!(callback, MIN, MAX, T)` invokes `callback!` once per arity:
//!   `callback!();`, `callback!(T0);`, `callback!(T0, T1);`, ... With several
//!   names, `all_tuples!(callback, 0, 2, P, M)`, every element is a group:
//!   `callback!((P0, M0), (P1, M1));`. This is the shape of
//!   `variadics_please::all_tuples`, which Bevy uses.
//! - `all_tuples_split!(callback, MIN, MAX, T)` invokes `callback!` with an
//!   initial segment and a last element: `callback!([], T1);`,
//!   `callback!([T1], T2);`, ... This is the shape of Axum's `all_the_tuples!`.
//! - `#[overloads]` on an inherent `impl` block turns several methods with the
//!   same name into one overloaded method, called with a tuple of arguments.
//!
//! Errors in the input become `compile_error!` invocations that point at the
//! offending tokens.

use proc_macro::{
    Delimiter, Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree,
};

/// An error message and the tokens it is about.
type Error = (String, Span);

// ---------------------------------------------------------------------------------
// all_tuples! and all_tuples_split!
// ---------------------------------------------------------------------------------

/// The parsed arguments of `all_tuples!(callback, MIN, MAX, Name, ...)`.
struct TupleArgs {
    callback: Vec<TokenTree>,
    min: usize,
    max: usize,
    names: Vec<Ident>,
}

// ANCHOR: all_tuples
/// Invoke `callback!` once for every arity from `MIN` to `MAX` (inclusive).
///
/// ```
/// use overload_macros::all_tuples;
///
/// trait Arity {
///     const ARITY: usize;
/// }
/// macro_rules! impl_arity {
///     ($($T:ident),*) => {
///         impl<$($T),*> Arity for ($($T,)*) {
///             const ARITY: usize = <[&str]>::len(&[$(stringify!($T)),*]);
///         }
///     };
/// }
/// all_tuples!(impl_arity, 0, 4, T);
///
/// assert_eq!(<(u8, char, bool)>::ARITY, 3);
/// ```
#[proc_macro]
pub fn all_tuples(input: TokenStream) -> TokenStream {
    let args = match parse_tuple_args(input) {
        Ok(args) => args,
        Err((msg, span)) => return compile_error(&msg, span),
    };
    (args.min..=args.max)
        .map(|n| {
            let elements = (0..n).map(|i| element(&args.names, i));
            invoke(&args.callback, join(elements))
        })
        .collect()
}
// ANCHOR_END: all_tuples

// ANCHOR: all_tuples_split
/// Invoke `callback!([T1, .., Tn-1], Tn)` for every arity `n` from `MIN` to `MAX`.
///
/// ```
/// use overload_macros::all_tuples_split;
///
/// trait Last {
///     type Last;
/// }
/// macro_rules! impl_last {
///     ([$($I:ident),*], $L:ident) => {
///         impl<$($I,)* $L> Last for ($($I,)* $L,) {
///             type Last = $L;
///         }
///     };
/// }
/// all_tuples_split!(impl_last, 1, 4, T);
///
/// let last: <(u8, char, bool) as Last>::Last = true;
/// assert!(last);
/// ```
#[proc_macro]
pub fn all_tuples_split(input: TokenStream) -> TokenStream {
    let args = match parse_tuple_args(input) {
        Ok(args) => args,
        Err((msg, span)) => return compile_error(&msg, span),
    };
    if let [_, second, ..] = args.names.as_slice() {
        return compile_error(
            "all_tuples_split! takes exactly one name",
            second.span(),
        );
    }
    if args.min < 1 {
        let msg = "all_tuples_split! needs MIN >= 1: every tuple needs a last element";
        return compile_error(msg, Span::call_site());
    }
    (args.min..=args.max)
        .map(|n| {
            let init = join((1..n).map(|i| element(&args.names, i)));
            let init = TokenTree::Group(Group::new(Delimiter::Bracket, init));
            invoke(&args.callback, join([init.into(), element(&args.names, n)]))
        })
        .collect()
}
// ANCHOR_END: all_tuples_split

fn parse_tuple_args(input: TokenStream) -> Result<TupleArgs, Error> {
    let usage = "expected `callback, MIN, MAX, Name` (more names are allowed)";
    let segments = split_top_level(input.into_iter().collect(), ',');
    let [callback, min, max, names @ ..] = segments.as_slice() else {
        return Err(err_here(usage));
    };
    if names.is_empty() || segments.iter().any(Vec::is_empty) {
        return Err(err_here(usage));
    }
    let number = |segment: &[TokenTree]| -> Result<usize, Error> {
        let msg = "MIN and MAX must be integer literals";
        match segment {
            [TokenTree::Literal(lit)] => lit
                .to_string()
                .parse()
                .map_err(|_| (msg.into(), lit.span())),
            _ => Err((msg.into(), segment[0].span())),
        }
    };
    let (min_span, min, max) = (min[0].span(), number(min)?, number(max)?);
    if min > max {
        return Err(("MIN must not be greater than MAX".into(), min_span));
    }
    let names = names
        .iter()
        .map(|segment| match segment.as_slice() {
            [TokenTree::Ident(name)] => Ok(name.clone()),
            _ => Err((
                "a name must be a single identifier".into(),
                segment[0].span(),
            )),
        })
        .collect::<Result<_, Error>>()?;
    Ok(TupleArgs {
        callback: callback.clone(),
        min,
        max,
        names,
    })
}

// ANCHOR: element
/// The `i`-th element of a tuple: `T3`, or `(P3, M3)` with several names.
fn element(names: &[Ident], i: usize) -> TokenStream {
    let ident = |name: &Ident| -> TokenStream {
        TokenTree::Ident(Ident::new(&format!("{name}{i}"), name.span())).into()
    };
    match names {
        [name] => ident(name),
        _ => paren(join(names.iter().map(ident))),
    }
}
// ANCHOR_END: element

/// `callback ! ( args ) ;`
fn invoke(callback: &[TokenTree], args: TokenStream) -> TokenStream {
    let mut out = stream(callback);
    out.extend([
        TokenTree::Punct(Punct::new('!', Spacing::Alone)),
        TokenTree::Group(Group::new(Delimiter::Parenthesis, args)),
        TokenTree::Punct(Punct::new(';', Spacing::Alone)),
    ]);
    out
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

// ---------------------------------------------------------------------------------
// #[overloads]
// ---------------------------------------------------------------------------------

// ANCHOR: overload_doc
/// Overload the methods of an inherent `impl` block by their arguments.
///
/// Methods with the same name become *clauses* of one overloaded method. For a
/// method `scale` of type `Shape`, the attribute generates a hidden trait
/// `__overload_Shape_scale<Args>`, implements it for `Shape` once per clause
/// (with `Args` = the tuple of the clause's argument types), and replaces the
/// clauses with one generic method that takes the tuple:
///
/// ```
/// use overload_macros::overloads;
///
/// struct Shape {
///     w: f64,
///     h: f64,
/// }
///
/// #[overloads]
/// impl Shape {
///     fn scale(&mut self, k: f64) {
///         self.w *= k;
///         self.h *= k;
///     }
///     fn scale(&mut self, kw: f64, kh: f64) {
///         self.w *= kw;
///         self.h *= kh;
///     }
/// }
///
/// let mut s = Shape { w: 1.0, h: 2.0 };
/// s.scale((3.0,));
/// s.scale((2.0, 0.5));
/// assert_eq!((s.w, s.h), (6.0, 3.0));
/// ```
///
/// All clauses of one name must have the same receiver (`&self`, `&mut self`,
/// `self`, or none for an associated function). Generic parameters of a clause
/// become generic parameters of its impl. A method name that appears once is
/// left alone.
// ANCHOR_END: overload_doc
#[proc_macro_attribute]
pub fn overloads(attr: TokenStream, item: TokenStream) -> TokenStream {
    if let Some(t) = attr.into_iter().next() {
        return compile_error("#[overloads] takes no arguments", t.span());
    }
    match expand_overload(item) {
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

// ANCHOR: expand_overload
fn expand_overload(item: TokenStream) -> Result<TokenStream, Error> {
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
    for t in self_ty {
        if let TokenTree::Ident(id) = t {
            let msg = match id.to_string().as_str() {
                "for" => "#[overloads] works on inherent impls, not trait impls",
                "where" => {
                    "#[overloads] does not support a where clause on the impl block"
                }
                _ => continue,
            };
            return Err((msg.into(), id.span()));
        }
    }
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
                let (decl, wrapper) =
                    overload_set(&trait_name, &impl_generics, self_ty, clauses)?;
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
    out.extend(brace(inherent));
    Ok(out)
}
// ANCHOR_END: expand_overload

// ANCHOR: overload_set
/// The hidden trait, its impls (one per clause) and the generic wrapper method.
fn overload_set(
    trait_name: &str,
    impl_generics: &[TokenTree],
    self_ty: &[TokenTree],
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
    let mut decl = code("#[doc(hidden)] #[allow(non_camel_case_types)] pub trait");
    decl.extend(code(trait_name));
    let mut trait_body = code("type Output; fn __call");
    trait_body.extend(paren(receiver(code("args: Args"))));
    trait_body.extend(code("-> Self::Output;"));
    decl.extend(code("<Args>"));
    decl.extend(brace(trait_body));

    // One impl per clause.
    let mut signatures = Vec::new();
    for c in clauses {
        let args_ty = paren(trailing_comma(join(
            c.params.iter().map(|(_, t)| stream(t)),
        )));
        let pats = paren(trailing_comma(join(
            c.params.iter().map(|(p, _)| stream(p)),
        )));
        signatures.push(args_ty.to_string());
        let output = c.ret.as_deref().map_or_else(|| code("()"), stream);
        let generics = join(
            [stream(impl_generics), stream(&c.generics)]
                .into_iter()
                .filter(|g| !g.is_empty()),
        );
        decl.extend(code("impl"));
        if !generics.is_empty() {
            decl.extend(angle(generics));
        }
        decl.extend(code(trait_name));
        decl.extend(angle(args_ty.clone()));
        decl.extend(code("for"));
        decl.extend(stream(self_ty));
        if !c.where_clause.is_empty() {
            decl.extend(code("where"));
            decl.extend(stream(&c.where_clause));
        }
        let mut body = code("type Output =");
        body.extend(output.clone());
        body.extend(code(";"));
        body.extend(stream(&c.attrs));
        body.extend(code("fn __call"));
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
    let mut wrapper = stream(&first.attrs);
    let list = signatures.join(", ").replace(" ,", ",");
    let doc = format!(" Overloaded: called with one of the argument tuples {list}.");
    wrapper.extend([TokenTree::Punct(Punct::new('#', Spacing::Alone))]);
    let mut doc_attr = code("doc =");
    doc_attr.extend([TokenTree::Literal(Literal::string(&doc))]);
    wrapper.extend([TokenTree::Group(Group::new(Delimiter::Bracket, doc_attr))]);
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
        if let Some(TokenTree::Group(g)) = cursor.peek()
            && g.delimiter() == Delimiter::Parenthesis
        {
            vis.extend(cursor.next().cloned());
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
