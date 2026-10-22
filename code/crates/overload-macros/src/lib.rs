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
    let mut out = TokenStream::new();
    for n in args.min..=args.max {
        let elements: Vec<TokenStream> =
            (0..n).map(|i| element(&args.names, i)).collect();
        out.extend(invoke(&args.callback, join(elements)));
    }
    out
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
    if args.names.len() != 1 {
        let span = args.names[1].span();
        return compile_error("all_tuples_split! takes exactly one name", span);
    }
    if args.min < 1 {
        let msg = "all_tuples_split! needs MIN >= 1: every tuple needs a last element";
        return compile_error(msg, Span::call_site());
    }
    let mut out = TokenStream::new();
    for n in args.min..=args.max {
        let init: Vec<TokenStream> = (1..n).map(|i| element(&args.names, i)).collect();
        let mut call = TokenStream::new();
        call.extend([TokenTree::Group(Group::new(Delimiter::Bracket, join(init)))]);
        call.extend([TokenTree::Punct(Punct::new(',', Spacing::Alone))]);
        call.extend(element(&args.names, n));
        out.extend(invoke(&args.callback, call));
    }
    out
}
// ANCHOR_END: all_tuples_split

fn parse_tuple_args(input: TokenStream) -> Result<TupleArgs, (String, Span)> {
    let usage = "expected `callback, MIN, MAX, Name` (more names are allowed)";
    let segments = split_top_level(input.into_iter().collect(), ',');
    if segments.len() < 4 || segments.iter().any(|s| s.is_empty()) {
        return Err((usage.to_string(), Span::call_site()));
    }
    let number = |segment: &[TokenTree]| -> Result<usize, (String, Span)> {
        match segment {
            [TokenTree::Literal(lit)] => {
                lit.to_string().parse::<usize>().map_err(|_| {
                    (
                        "MIN and MAX must be integer literals".to_string(),
                        lit.span(),
                    )
                })
            }
            _ => Err((
                "MIN and MAX must be integer literals".to_string(),
                segment[0].span(),
            )),
        }
    };
    let min = number(&segments[1])?;
    let max = number(&segments[2])?;
    if min > max {
        return Err((
            "MIN must not be greater than MAX".to_string(),
            segments[1][0].span(),
        ));
    }
    let mut names = Vec::new();
    for segment in &segments[3..] {
        match segment.as_slice() {
            [TokenTree::Ident(name)] => names.push(name.clone()),
            _ => {
                return Err((
                    "a name must be a single identifier".into(),
                    segment[0].span(),
                ));
            }
        }
    }
    Ok(TupleArgs {
        callback: segments[0].clone(),
        min,
        max,
        names,
    })
}

// ANCHOR: element
/// The `i`-th element of a tuple: `T3`, or `(P3, M3)` with several names.
fn element(names: &[Ident], i: usize) -> TokenStream {
    let idents: Vec<TokenStream> = names
        .iter()
        .map(|name| {
            TokenTree::Ident(Ident::new(&format!("{name}{i}"), name.span())).into()
        })
        .collect();
    if idents.len() == 1 {
        idents.into_iter().next().unwrap()
    } else {
        TokenTree::Group(Group::new(Delimiter::Parenthesis, join(idents))).into()
    }
}
// ANCHOR_END: element

/// `callback ! ( args ) ;`
fn invoke(callback: &[TokenTree], args: TokenStream) -> TokenStream {
    let mut out: TokenStream = callback.iter().cloned().collect();
    out.extend([
        TokenTree::Punct(Punct::new('!', Spacing::Alone)),
        TokenTree::Group(Group::new(Delimiter::Parenthesis, args)),
        TokenTree::Punct(Punct::new(';', Spacing::Alone)),
    ]);
    out
}

/// Join token streams with commas.
fn join(items: Vec<TokenStream>) -> TokenStream {
    let mut out = TokenStream::new();
    for (i, item) in items.into_iter().enumerate() {
        if i > 0 {
            out.extend([TokenTree::Punct(Punct::new(',', Spacing::Alone))]);
        }
        out.extend(item);
    }
    out
}

/// `compile_error!("msg");`, reported at `span`.
fn compile_error(msg: &str, span: Span) -> TokenStream {
    let mut lit = Literal::string(msg);
    lit.set_span(span);
    let mut tokens = vec![
        TokenTree::Ident(Ident::new("compile_error", span)),
        TokenTree::Punct(Punct::new('!', Spacing::Alone)),
        TokenTree::Group(Group::new(
            Delimiter::Parenthesis,
            TokenTree::Literal(lit).into(),
        )),
        TokenTree::Punct(Punct::new(';', Spacing::Alone)),
    ];
    for t in &mut tokens {
        t.set_span(span);
    }
    tokens.into_iter().collect()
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

type Error = (String, Span);

// ANCHOR: expand_overload
fn expand_overload(item: TokenStream) -> Result<TokenStream, Error> {
    let tokens: Vec<TokenTree> = item.into_iter().collect();
    let mut i = 0;
    // Outer attributes of the impl block (those after #[overloads]).
    let mut outer_attrs = Vec::new();
    while is_punct(tokens.get(i), '#') {
        outer_attrs.push(tokens[i].clone());
        outer_attrs.push(
            tokens
                .get(i + 1)
                .cloned()
                .ok_or(err_here("bad attribute"))?,
        );
        i += 2;
    }
    match tokens.get(i) {
        Some(TokenTree::Ident(id)) if id.to_string() == "impl" => i += 1,
        Some(t) => {
            return Err((
                "#[overloads] goes on an inherent `impl` block".into(),
                t.span(),
            ));
        }
        None => return Err(err_here("#[overloads] goes on an inherent `impl` block")),
    }
    let mut impl_generics = Vec::new();
    if is_punct(tokens.get(i), '<') {
        let end = matching_angle(&tokens, i)?;
        impl_generics = tokens[i + 1..end].to_vec();
        i = end + 1;
    }
    let body_index = tokens.len() - 1;
    let body = match &tokens[body_index] {
        TokenTree::Group(g) if g.delimiter() == Delimiter::Brace => g.clone(),
        t => return Err(("expected the body of the impl block".into(), t.span())),
    };
    let self_ty = tokens[i..body_index].to_vec();
    for t in &self_ty {
        if let TokenTree::Ident(id) = t {
            let word = id.to_string();
            if word == "for" {
                return Err((
                    "#[overloads] works on inherent impls, not trait impls".into(),
                    id.span(),
                ));
            }
            if word == "where" {
                let msg =
                    "#[overloads] does not support a where clause on the impl block";
                return Err((msg.into(), id.span()));
            }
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
        .ok_or(("cannot find the name of the type".to_string(), body.span()))?;

    let items = split_items(body.stream().into_iter().collect())?;

    // Group the methods by name, in order of first appearance.
    let mut names: Vec<String> = Vec::new();
    for item in &items {
        if let ImplItem::Method(m) = item {
            let name = m.name.to_string();
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    let count = |name: &str| {
        items
            .iter()
            .filter(
                |it| matches!(it, ImplItem::Method(m) if m.name.to_string() == name),
            )
            .count()
    };

    let mut traits = TokenStream::new();
    let mut inherent = TokenStream::new();
    let mut emitted: Vec<String> = Vec::new();
    for item in &items {
        let m = match item {
            ImplItem::Other(tokens) => {
                inherent.extend(tokens.iter().cloned());
                continue;
            }
            ImplItem::Method(m) => m,
        };
        let name = m.name.to_string();
        if count(&name) == 1 {
            inherent.extend(m.original.iter().cloned());
            continue;
        }
        if emitted.contains(&name) {
            continue;
        }
        emitted.push(name.clone());
        let clauses: Vec<&Method> = items
            .iter()
            .filter_map(|it| match it {
                ImplItem::Method(c) if c.name.to_string() == name => Some(c),
                _ => None,
            })
            .collect();
        let trait_name = format!("__overload_{type_name}_{name}");
        let (decl, wrapper) =
            overload_set(&trait_name, &impl_generics, &self_ty, &clauses)?;
        traits.extend(decl);
        inherent.extend(wrapper);
    }

    let mut out = traits;
    out.extend(outer_attrs);
    out.extend(code("impl"));
    if !impl_generics.is_empty() {
        out.extend(angle(impl_generics.clone()));
    }
    out.extend(self_ty);
    out.extend([TokenTree::Group(Group::new(Delimiter::Brace, inherent))]);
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
                "all overloads of `{}` must have the same receiver (`{}` here, `{}` in the first)",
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
            ts.extend(r.iter().cloned());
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
        let tys: Vec<TokenStream> = c.params.iter().map(|(_, t)| stream(t)).collect();
        let pats: Vec<TokenStream> = c.params.iter().map(|(p, _)| stream(p)).collect();
        let args_ty = paren(trailing_comma(join(tys.clone())));
        signatures.push(args_ty.to_string());
        let output = match &c.ret {
            Some(r) => stream(r),
            None => code("()"),
        };
        let mut generics = impl_generics.to_vec();
        if !c.generics.is_empty() {
            if !generics.is_empty() {
                generics.extend(code(","));
            }
            generics.extend(c.generics.iter().cloned());
        }
        decl.extend(code("impl"));
        if !generics.is_empty() {
            decl.extend(angle(generics));
        }
        decl.extend(code(trait_name));
        decl.extend(angle(args_ty.clone().into_iter().collect()));
        decl.extend(code("for"));
        decl.extend(self_ty.iter().cloned());
        if !c.where_clause.is_empty() {
            decl.extend(code("where"));
            decl.extend(c.where_clause.iter().cloned());
        }
        let mut body = code("type Output =");
        body.extend(output.clone());
        body.extend(code(";"));
        body.extend(c.attrs.iter().cloned());
        body.extend(code("fn __call"));
        let mut arg = paren(trailing_comma(join(pats)));
        arg.extend(code(":"));
        arg.extend(args_ty);
        body.extend(paren(receiver(arg)));
        body.extend(code("->"));
        body.extend(output);
        body.extend([TokenTree::Group(c.body.clone())]);
        decl.extend(brace(body));
    }

    // The wrapper: `fn m<Args>(self, args: Args) -> <Self as Trait<Args>>::Output`.
    let mut wrapper: TokenStream = first.attrs.iter().cloned().collect();
    let list = signatures.join(", ").replace(" ,", ",");
    let doc = format!(" Overloaded: called with one of the argument tuples {list}.");
    wrapper.extend([TokenTree::Punct(Punct::new('#', Spacing::Alone))]);
    let mut doc_attr = code("doc =");
    doc_attr.extend([TokenTree::Literal(Literal::string(&doc))]);
    wrapper.extend([TokenTree::Group(Group::new(Delimiter::Bracket, doc_attr))]);
    wrapper.extend(first.vis.iter().cloned());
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
    let mut items = Vec::new();
    let mut current: Vec<TokenTree> = Vec::new();
    let mut seen_fn = false;
    for t in tokens {
        let ends_fn = seen_fn
            && matches!(&t, TokenTree::Group(g) if g.delimiter() == Delimiter::Brace);
        let ends_other = !seen_fn
            && (is_punct(Some(&t), ';')
                || matches!(&t, TokenTree::Group(g) if g.delimiter() == Delimiter::Brace));
        if matches!(&t, TokenTree::Ident(id) if id.to_string() == "fn") {
            seen_fn = true;
        }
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
    let original = tokens.clone();
    let mut i = 0;
    let mut attrs = Vec::new();
    while is_punct(tokens.get(i), '#') {
        attrs.push(tokens[i].clone());
        i += 1;
        if is_punct(tokens.get(i), '!') {
            attrs.push(tokens[i].clone());
            i += 1;
        }
        attrs.push(tokens.get(i).cloned().ok_or(err_here("bad attribute"))?);
        i += 1;
    }
    let mut vis = Vec::new();
    if is_ident(tokens.get(i), "pub") {
        vis.push(tokens[i].clone());
        i += 1;
        if let Some(TokenTree::Group(g)) = tokens.get(i)
            && g.delimiter() == Delimiter::Parenthesis
        {
            vis.push(tokens[i].clone());
            i += 1;
        }
    }
    let mut qualifiers = Vec::new();
    while !is_ident(tokens.get(i), "fn") {
        qualifiers.push(tokens.get(i).cloned().ok_or(err_here("expected `fn`"))?);
        i += 1;
    }
    i += 1; // `fn`
    let name = match tokens.get(i) {
        Some(TokenTree::Ident(id)) => id.clone(),
        Some(t) => return Err(("expected the name of the method".into(), t.span())),
        None => return Err(err_here("expected the name of the method")),
    };
    i += 1;
    let mut generics = Vec::new();
    if is_punct(tokens.get(i), '<') {
        let end = matching_angle(&tokens, i)?;
        generics = tokens[i + 1..end].to_vec();
        i = end + 1;
    }
    let args = match tokens.get(i) {
        Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis => {
            g.clone()
        }
        Some(t) => return Err(("expected the argument list".into(), t.span())),
        None => return Err(err_here("expected the argument list")),
    };
    i += 1;
    let body = match tokens.last() {
        Some(TokenTree::Group(g)) => g.clone(),
        _ => return Err(("expected the body of the method".into(), name.span())),
    };
    let signature_end = tokens.len() - 1;
    let mut ret = None;
    let mut where_clause = Vec::new();
    if is_punct(tokens.get(i), '-') && is_punct(tokens.get(i + 1), '>') {
        let start = i + 2;
        let end = (start..signature_end)
            .find(|&k| is_ident(tokens.get(k), "where"))
            .unwrap_or(signature_end);
        ret = Some(tokens[start..end].to_vec());
        i = end;
    }
    if is_ident(tokens.get(i), "where") {
        where_clause = tokens[i + 1..signature_end].to_vec();
    }

    let mut receiver = None;
    let mut params = Vec::new();
    for (k, param) in split_top_level(args.stream().into_iter().collect(), ',')
        .into_iter()
        .enumerate()
    {
        if param.is_empty() {
            continue;
        }
        if k == 0 && param.iter().any(|t| is_ident(Some(t), "self")) {
            receiver = Some(param);
            continue;
        }
        let colon = (0..param.len())
            .find(|&j| {
                is_punct(param.get(j), ':')
                    && matches!(&param[j], TokenTree::Punct(p) if p.spacing() == Spacing::Alone)
                    && !(j > 0
                        && matches!(&param[j - 1],
                            TokenTree::Punct(p) if p.as_char() == ':' && p.spacing() == Spacing::Joint))
            })
            .ok_or(("expected `pattern: Type`".to_string(), param[0].span()))?;
        params.push((param[..colon].to_vec(), param[colon + 1..].to_vec()));
    }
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
        body,
        original,
    })
}

// ---------------------------------------------------------------------------------
// Token helpers
// ---------------------------------------------------------------------------------

/// Split at `sep` outside of `<...>` (groups are single tokens already).
fn split_top_level(tokens: Vec<TokenTree>, sep: char) -> Vec<Vec<TokenTree>> {
    let mut out = vec![Vec::new()];
    let mut depth = 0usize;
    let mut prev_arrow_dash = false;
    for t in tokens {
        if let TokenTree::Punct(p) = &t {
            match p.as_char() {
                '<' => depth += 1,
                '>' if !prev_arrow_dash => depth = depth.saturating_sub(1),
                c if c == sep && depth == 0 => {
                    out.push(Vec::new());
                    prev_arrow_dash = false;
                    continue;
                }
                _ => {}
            }
        }
        prev_arrow_dash = matches!(&t, TokenTree::Punct(p) if p.as_char() == '-' && p.spacing() == Spacing::Joint);
        out.last_mut().unwrap().push(t);
    }
    if out.last().is_some_and(|s| s.is_empty()) && out.len() > 1 {
        out.pop();
    }
    out
}

/// The index of the `>` that closes the `<` at `open`.
fn matching_angle(tokens: &[TokenTree], open: usize) -> Result<usize, Error> {
    let mut depth = 0usize;
    for k in open..tokens.len() {
        if let TokenTree::Punct(p) = &tokens[k] {
            let arrow = k > 0
                && matches!(&tokens[k - 1],
                    TokenTree::Punct(q) if q.as_char() == '-' && q.spacing() == Spacing::Joint);
            match p.as_char() {
                '<' => depth += 1,
                '>' if !arrow => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(k);
                    }
                }
                _ => {}
            }
        }
    }
    Err(("unclosed `<`".into(), tokens[open].span()))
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
    let words = |a: &TokenTree, b: &TokenTree| {
        matches!((a, b), (TokenTree::Ident(_), TokenTree::Ident(_)))
    };
    let ts = tokens.unwrap_or(&[]);
    ts.iter()
        .enumerate()
        .map(|(i, t)| {
            if i > 0 && words(&ts[i - 1], t) {
                format!(" {t}")
            } else {
                t.to_string()
            }
        })
        .collect()
}

fn paren(inner: TokenStream) -> TokenStream {
    TokenTree::Group(Group::new(Delimiter::Parenthesis, inner)).into()
}

fn brace(inner: TokenStream) -> TokenStream {
    TokenTree::Group(Group::new(Delimiter::Brace, inner)).into()
}

/// `< inner >`
fn angle(inner: Vec<TokenTree>) -> TokenStream {
    let mut out = code("<");
    out.extend(inner);
    out.extend(code(">"));
    out
}

/// Add a trailing comma to a non-empty list, so that `(T)` becomes the tuple `(T,)`.
fn trailing_comma(list: TokenStream) -> TokenStream {
    let mut out = list.clone();
    if !list.is_empty() {
        out.extend(code(","));
    }
    out
}
