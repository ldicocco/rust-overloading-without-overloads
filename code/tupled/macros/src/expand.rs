//! Writes the overloaded methods. A method `m` with clauses for `(A,)` and `(A, B)`
//! becomes a hidden trait, one impl of it per clause, and one generic method:
//!
//! ```text
//! trait __overload_T_m<Args> { type Output; fn __call(&self, args: Args) -> .. }
//! impl __overload_T_m<(A,)> for T { .. }
//! impl __overload_T_m<(A, B)> for T { .. }
//! impl T {
//!     fn m<Args>(&self, args: Args) -> .. where Self: __overload_T_m<Args> { .. }
//! }
//! ```
//!
//! The trait and the method have the visibility of the clauses.

use proc_macro::{Delimiter, Group, Literal, Span, TokenStream, TokenTree};

use crate::parse::{ImplBlock, Item, Method, plain_name};
use crate::tokens::{
    Error, angle, brace, code, comma_list, is_ident, is_punct, leaves, located_at,
    paren, split_commas, stream,
};

/// The expansion of `#[overloads]`.
pub(crate) fn overloads(
    attribute: TokenStream,
    item: TokenStream,
) -> Result<TokenStream, Error> {
    if let Some(token) = attribute.into_iter().next() {
        return Err(Error::new("#[overloads] takes no arguments", token.span()));
    }
    let item = Vec::from_iter(item);
    let block = ImplBlock::parse(&item)?;
    let type_name = block.type_name()?;
    let body = Vec::from_iter(block.body.stream());
    let items = Item::parse_all(&body)?;

    let mut traits = TokenStream::new();
    let mut methods = TokenStream::new();
    for item in &items {
        let method = match item {
            Item::Method(method) => method,
            Item::Other(tokens) => {
                methods.extend(stream(tokens));
                continue;
            }
        };
        let name = method.name.to_string();
        let clauses: Vec<&Method> = items
            .iter()
            .filter_map(|item| match item {
                Item::Method(clause) => Some(clause),
                Item::Other(_) => None,
            })
            .filter(|clause| clause.name.to_string() == name)
            .collect();
        match clauses.as_slice() {
            // A name that appears once is left alone.
            [_] => methods.extend(stream(method.tokens)),
            // The generated method goes where the first clause was.
            [first, ..] if std::ptr::eq(*first, method) => {
                clauses.iter().try_for_each(|clause| check(clause, first))?;
                let set = OverloadSet {
                    block: &block,
                    first,
                    clauses: &clauses,
                    trait_name: format!(
                        "__overload_{type_name}_{}",
                        plain_name(method.name)
                    ),
                };
                traits.extend(set.trait_definition());
                traits.extend(clauses.iter().map(|clause| set.clause(clause)));
                methods.extend(set.method());
            }
            // A later clause, already there.
            _ => {}
        }
    }

    let mut body = Group::new(Delimiter::Brace, methods);
    body.set_span(block.body.span());
    traits.extend(stream(block.header));
    traits.extend([TokenTree::Group(body)]);
    Ok(traits)
}

/// Reject what is legal in a method and not in the generated impl, with a message
/// about the method instead of an error about the impl.
fn check(clause: &Method<'_>, first: &Method<'_>) -> Result<(), Error> {
    if let Some(qualifier) = clause.qualifiers.first() {
        let message =
            "overloaded methods cannot be `const`, `async`, `unsafe` or `extern`";
        return Err(Error::new(message, qualifier.span()));
    }

    // The generated method has one visibility and one receiver. Taking those of the
    // first clause would make a private clause public without a word.
    for (what, here, there) in [
        ("visibility", clause.visibility, first.visibility),
        (
            "receiver",
            clause.plain_receiver().unwrap_or_default(),
            first.plain_receiver().unwrap_or_default(),
        ),
    ] {
        let [here, there] = [here, there].map(|tokens| describe(stream(tokens)));
        if here != there {
            let message = format!(
                "all clauses of `{}` must have the same {what} ({here} here, {there} in \
                 the first)",
                clause.name
            );
            return Err(Error::new(message, clause.name.span()));
        }
    }
    let receiver = leaves(stream(clause.receiver.as_deref().unwrap_or_default()));
    let named_lifetime = receiver.windows(2).find(|pair| {
        is_punct(&pair[0], '\'')
            && !is_ident(&pair[1], "static")
            && !is_ident(&pair[1], "_")
    });
    if let Some([tick, _]) = named_lifetime {
        let message = "the receiver of an overloaded method cannot name a lifetime";
        return Err(Error::new(message, tick.span()));
    }

    let impl_trait = |ty| leaves(stream(ty)).into_iter().find(|t| is_ident(t, "impl"));
    if let Some(keyword) = clause.arguments.iter().find_map(|arg| impl_trait(&arg.ty)) {
        let message = "an overloaded method cannot take an `impl Trait` argument: use a \
                       generic parameter";
        return Err(Error::new(message, keyword.span()));
    }
    let Some(output) = clause.output else {
        return Ok(());
    };
    if let Some(keyword) = impl_trait(output) {
        let message =
            "an overloaded method cannot return `impl Trait`: name the type, or box it";
        return Err(Error::new(message, keyword.span()));
    }

    let output = leaves(stream(output));
    // A lifetime left out in a function type is fine. Leave such a type to rustc.
    let has_function = output.iter().any(|t| {
        ["fn", "Fn", "FnMut", "FnOnce"]
            .iter()
            .any(|word| is_ident(t, word))
    });
    let borrow = output.windows(2).find(|pair| {
        let lifetime = is_punct(&pair[1], '\'');
        (is_punct(&pair[0], '&') && !lifetime)
            || (is_punct(&pair[0], '\'') && is_ident(&pair[1], "_"))
    });
    match borrow {
        Some([start, _]) if !has_function => {
            let message = "an overloaded method cannot return a borrow without a named \
                           lifetime: name the lifetime of the argument it borrows from, \
                           or return an owned value";
            Err(Error::new(message, start.span()))
        }
        _ => Ok(()),
    }
}

/// An overloaded method.
struct OverloadSet<'a> {
    block: &'a ImplBlock<'a>,
    first: &'a Method<'a>,
    clauses: &'a [&'a Method<'a>],
    trait_name: String,
}

impl OverloadSet<'_> {
    /// The hidden trait. Its parameter `Args` is the tuple of the argument types. It is
    /// as visible as the method: a `pub` trait would let others call a private method
    /// through it, and could not mention private types.
    fn trait_definition(&self) -> TokenStream {
        let attributes = format!(
            "#[doc(hidden)] #[allow(non_camel_case_types)] \
             #[diagnostic::on_unimplemented( \
                 message = \"no overload of `{name}` takes the arguments `{{Args}}`\", \
                 label = \"no overload of `{name}` takes these arguments\", \
                 note = \"the arguments of an overloaded method are one tuple: \
                         `{name}((a, b))`, or `call!` around `{name}(a, b)`\" \
             )]",
            name = self.first.name,
        );
        let body = TokenStream::from_iter([
            code("type Output; fn __call"),
            parameters(self.first.plain_receiver(), code("args: Args")),
            code("-> Self::Output;"),
        ]);
        TokenStream::from_iter([
            code(&attributes),
            stream(self.first.visibility),
            code(&format!("trait {}<Args>", self.trait_name)),
            brace(body),
        ])
    }

    /// The impl of the trait for one clause.
    fn clause(&self, clause: &Method<'_>) -> TokenStream {
        // The header is reported at the name of the method, so that two clauses in
        // conflict are what an E0119 points at. The compiler can only do so if the
        // first and the last token of the header, which may be the last comma, have
        // the same kind of span. The user's tokens in between keep their own.
        let name = Span::call_site().located_at(clause.name.span());
        let at_name = |tokens| located_at(tokens, name);

        let types = paren(comma_list(clause.arguments.iter().map(|arg| &arg.ty[..])));
        let patterns = paren(comma_list(
            clause.arguments.iter().map(|arg| &arg.pattern[..]),
        ));
        let output = clause.output.map_or_else(|| code("()"), stream);
        // Lifetimes come before types and constants.
        let (lifetimes, others): (Vec<_>, Vec<_>) = split_commas(self.block.generics)
            .chain(split_commas(clause.generics))
            .partition(|parameter| {
                leaves(stream(parameter))
                    .first()
                    .is_some_and(|t| is_punct(t, '\''))
            });
        let predicates =
            split_commas(self.block.predicates).chain(split_commas(clause.predicates));

        let lints = attributes(self.block.attributes, |name| {
            matches!(name, "allow" | "warn" | "deny" | "forbid")
        });
        let cfg = attributes(clause.attributes, |name| name == "cfg");
        let others_of_clause = attributes(clause.attributes, |name| {
            !matches!(name, "cfg" | "doc" | "must_use")
        });
        let body = TokenStream::from_iter([
            code("type Output ="),
            output.clone(),
            code(";"),
            others_of_clause.map(stream).collect(),
            code("fn __call"),
            parameters(
                clause.receiver.as_deref(),
                TokenStream::from_iter([patterns, code(":"), types.clone()]),
            ),
            code("->"),
            output,
            clause.body.clone().into(),
        ]);
        TokenStream::from_iter([
            cfg.chain(lints).map(stream).collect(),
            at_name(code("impl")),
            angle(comma_list(lifetimes.into_iter().chain(others))),
            at_name(code(&self.trait_name)),
            angle(types),
            at_name(code("for")),
            at_name(stream(self.block.self_ty)),
            at_name(code("where")),
            predicates
                .flat_map(|predicate| [stream(predicate), at_name(code(","))])
                .collect(),
            brace(body),
        ])
    }

    /// The method that the user sees and calls.
    fn method(&self) -> TokenStream {
        let receiver = self.first.plain_receiver();
        let of_all = |wanted: &'static str| {
            self.clauses
                .iter()
                .find_map(|clause| {
                    attributes(clause.attributes, |name| name == wanted).next()
                })
                .map(stream)
        };
        let clause_call = format!("<Self as {}<__Args>>", self.trait_name);
        TokenStream::from_iter([
            self.documentation(),
            ["must_use", "track_caller"]
                .into_iter()
                .filter_map(of_all)
                .collect(),
            stream(self.first.visibility),
            code("fn"),
            TokenTree::from(self.first.name.clone()).into(),
            code("<__Args>"),
            parameters(receiver, code("args: __Args")),
            code(&format!(
                "-> {clause_call}::Output where Self: {}<__Args>",
                self.trait_name
            )),
            brace(TokenStream::from_iter([
                code(&format!("{clause_call}::__call")),
                paren(code(if receiver.is_some() {
                    "self, args"
                } else {
                    "args"
                })),
            ])),
        ])
    }

    /// The documentation of all clauses, each under its signature.
    fn documentation(&self) -> TokenStream {
        let introduction =
            doc_line(" Overloaded: takes the arguments of one clause as a tuple.");
        let clauses = self.clauses.iter().flat_map(|clause| {
            let documentation = attributes(clause.attributes, |name| name == "doc");
            [doc_line(""), doc_line(&heading(clause)), doc_line("")]
                .into_iter()
                .chain(documentation.map(stream))
        });
        std::iter::once(introduction).chain(clauses).collect()
    }
}

/// `(receiver, arguments)`
fn parameters(receiver: Option<&[TokenTree]>, arguments: TokenStream) -> TokenStream {
    paren(TokenStream::from_iter([comma_list(receiver), arguments]))
}

/// `` **`scale(k: f64) -> f64`** ``, the title of a clause in the documentation.
fn heading(clause: &Method<'_>) -> String {
    let arguments: Vec<String> = clause
        .arguments
        .iter()
        .map(|arg| format!("{}: {}", stream(&arg.pattern), stream(&arg.ty)))
        .collect();
    let output = clause
        .output
        .map_or_else(String::new, |ty| format!(" -> {}", stream(ty)));
    format!(" **`{}({}){output}`**", clause.name, arguments.join(", "))
}

/// `#[doc = "text"]`
fn doc_line(text: &str) -> TokenStream {
    let documentation = TokenStream::from_iter([
        code("doc ="),
        TokenTree::from(Literal::string(text)).into(),
    ]);
    let brackets = TokenTree::from(Group::new(Delimiter::Bracket, documentation));
    TokenStream::from_iter([code("#"), brackets.into()])
}

/// The attributes of a list, each `#` and `[...]`, whose names are `wanted`.
fn attributes(
    list: &[TokenTree],
    wanted: impl Fn(&str) -> bool,
) -> impl Iterator<Item = &[TokenTree]> {
    list.chunks_exact(2).filter(move |attribute| {
        let name = match attribute {
            // The name is in a group of its own in a `$meta:meta` of a macro.
            [_, TokenTree::Group(group)] => leaves(group.stream()).into_iter().next(),
            _ => None,
        };
        name.is_some_and(|name| wanted(&name.to_string()))
    })
}

/// The tokens in backquotes for a message, or `none`.
fn describe(tokens: TokenStream) -> String {
    let text = compact(tokens);
    if text.is_empty() {
        "none".to_string()
    } else {
        format!("`{text}`")
    }
}

/// The tokens without spaces, except between two words: `mut self`. The groups
/// without delimiters around the fragments of a macro do not show.
fn compact(tokens: TokenStream) -> String {
    let mut text = String::new();
    let mut after_word = false;
    for token in tokens {
        let word = matches!(token, TokenTree::Ident(_));
        if after_word && word {
            text.push(' ');
        }
        after_word = word;
        match token {
            TokenTree::Group(group) if group.delimiter() == Delimiter::None => {
                text.push_str(&compact(group.stream()));
            }
            token => text.push_str(&token.to_string()),
        }
    }
    text
}
