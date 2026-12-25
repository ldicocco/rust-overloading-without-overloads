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

use proc_macro::{Delimiter, Group, Span, TokenStream, TokenTree};

use crate::attributes::{Attribute, BUDGET, one_of, while_there};
use crate::parse::{ImplBlock, Item, Method, open_methods, plain_name, split_body};
use crate::tokens::{
    Error, angle, brace, code, comma_list, is_ident, is_punct, leaves, located_at,
    paren, split_commas, stream, ungrouped,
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
    let body = open_methods(block.body.stream());
    let (inner_attributes, items) = split_body(&body)?;
    // Lint levels of the block are for its clauses too, which end up outside of it.
    let inner = Attribute::parse_all(inner_attributes);
    let lints: Vec<&Attribute> = block
        .attributes
        .iter()
        .chain(&inner)
        .filter(|attribute| {
            ["allow", "warn", "deny", "forbid"]
                .iter()
                .any(|level| attribute.is(level))
        })
        .collect();

    let mut traits = TokenStream::new();
    let mut methods = stream(inner_attributes);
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
                    lints: &lints,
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
    traits.extend([body]);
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
    let named_lifetime = receiver.array_windows().find(|[tick, name]| {
        is_punct(tick, '\'') && !is_ident(name, "static") && !is_ident(name, "_")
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
    let borrow = output.array_windows().find(|[start, next]| {
        (is_punct(start, '&') && !is_punct(next, '\''))
            || (is_punct(start, '\'') && is_ident(next, "_"))
    });
    if let Some([start, _]) = borrow
        && !has_function
    {
        let message = "an overloaded method cannot return a borrow without a named \
                       lifetime: name the lifetime of the argument it borrows from, or \
                       return an owned value";
        return Err(Error::new(message, start.span()));
    }
    Ok(())
}

/// An overloaded method.
struct OverloadSet<'a> {
    block: &'a ImplBlock<'a>,
    lints: &'a [&'a Attribute],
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

        let (cfg, others_of_clause): (Vec<_>, Vec<_>) = clause
            .attributes
            .iter()
            .filter(|a| !a.is_documentation() && !a.is("must_use"))
            .partition(|attribute| attribute.is("cfg"));
        let body = TokenStream::from_iter([
            code("type Output ="),
            output.clone(),
            code(";"),
            others_of_clause
                .into_iter()
                .map(Attribute::to_tokens)
                .collect(),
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
            cfg.into_iter()
                .chain(self.lints.iter().copied())
                .map(Attribute::to_tokens)
                .collect(),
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
        // One of these on any clause is for the method, as long as the clause is there.
        let of_any_clause = |name| {
            one_of(
                name,
                self.clauses.iter().map(|clause| &clause.attributes[..]),
            )
        };
        let clause_call = format!("<Self as {}<__Args>>", self.trait_name);
        // The `self` of the receiver. If that comes from the caller of a `macro_rules!`
        // macro, one of our own would be a different name.
        let this = receiver
            .and_then(|receiver| {
                let mut tokens = leaves(stream(receiver)).into_iter();
                tokens.find(|token| is_ident(token, "self"))
            })
            .map(|this| [this.into(), code(",")]);
        TokenStream::from_iter([
            self.documentation(),
            of_any_clause("must_use"),
            of_any_clause("track_caller"),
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
                self.decisions(),
                code(&format!("{clause_call}::__call")),
                paren(this.into_iter().flatten().chain([code("args")]).collect()),
            ])),
        ])
    }

    /// For each clause with a `cfg_attr`, an empty constant with all its conditions.
    ///
    /// Not every condition reaches the method: that gets one `must_use` at most. Without
    /// the constant, nobody would hear of a mistake in the others. The body of the method
    /// is the place for it, because the lint levels of the block hold there.
    fn decisions(&self) -> TokenStream {
        self.clauses
            .iter()
            .map(|clause| &clause.attributes)
            .filter(|attributes| attributes.iter().any(Attribute::is_conditional))
            .flat_map(|attributes| {
                let conditions = attributes.iter().map(Attribute::decision);
                conditions.chain([code("const _: () = ();")])
            })
            .collect()
    }

    /// The documentation of the clauses that are there, each under its signature.
    fn documentation(&self) -> TokenStream {
        let introduction = Attribute::doc(
            " Overloaded: takes the arguments of one clause as a tuple.",
        );
        let mut budget = BUDGET;
        let clauses = self.clauses.iter().flat_map(|clause| {
            let heading = ["", &heading(clause), ""].map(Attribute::doc);
            let texts = clause.attributes.iter().filter(|a| a.is_documentation());
            let lines = Vec::from_iter(heading.iter().chain(texts));
            while_there(&clause.attributes, &lines, &mut budget)
        });
        TokenStream::from_iter([introduction.to_tokens(), clauses.collect()])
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

/// The tokens in backquotes for a message, or `none`.
fn describe(tokens: TokenStream) -> String {
    let text = compact(tokens);
    if text.is_empty() {
        "none".to_string()
    } else {
        format!("`{text}`")
    }
}

/// The tokens without spaces, except between two words: `mut self`.
fn compact(tokens: TokenStream) -> String {
    let mut text = String::new();
    let mut after_word = false;
    for token in ungrouped(tokens) {
        let word = matches!(token, TokenTree::Ident(_));
        if after_word && word {
            text.push(' ');
        }
        text.push_str(&token.to_string());
        after_word = word;
    }
    text
}
