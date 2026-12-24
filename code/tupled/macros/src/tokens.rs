//! Small tools for lists of tokens.

use proc_macro::{Delimiter, Group, Literal, Spacing, Span, TokenStream, TokenTree};

/// What is wrong with the input, and the tokens it is about.
pub(crate) struct Error {
    message: String,
    span: Span,
}

impl Error {
    pub(crate) fn new(message: impl Into<String>, span: Span) -> Self {
        Self {
            message: message.into(),
            span,
        }
    }

    /// The invocation of `compile_error!` that reports the error at its tokens.
    pub(crate) fn into_compile_error(self) -> TokenStream {
        let message = TokenTree::from(Literal::string(&self.message));
        let invocation = TokenStream::from_iter([
            code("::core::compile_error!"),
            brace(message.into()),
        ]);
        located_at(invocation, self.span)
    }
}

/// Counts the angle brackets around a token, which unlike the other brackets are
/// not groups.
#[derive(Default)]
pub(crate) struct Angles {
    open: usize,
    after_dash: bool,
}

impl Angles {
    /// Is the next token of the list outside of all `<...>`? The brackets
    /// themselves count as outside.
    pub(crate) fn outside(&mut self, token: &TokenTree) -> bool {
        // The `>` of `->` closes nothing.
        let arrow = self.after_dash && is_punct(token, '>');
        self.after_dash = is_punct(token, '-');
        if is_punct(token, '>') && !arrow {
            self.open = self.open.saturating_sub(1);
        }
        let outside = self.open == 0;
        if is_punct(token, '<') {
            self.open += 1;
        }
        outside
    }
}

/// The non-empty parts of a list with commas between them. A comma inside of
/// `<...>` separates nothing.
pub(crate) fn split_commas(tokens: &[TokenTree]) -> impl Iterator<Item = &[TokenTree]> {
    let mut angles = Angles::default();
    tokens
        .split(move |t| angles.outside(t) && is_punct(t, ','))
        .filter(|part| !part.is_empty())
}

/// Split at the first colon that is not half of a `::`.
pub(crate) fn split_colon(
    tokens: &[TokenTree],
) -> Option<(&[TokenTree], &[TokenTree])> {
    let mut positions = tokens.iter().enumerate();
    while let Some((at, token)) = positions.next() {
        let TokenTree::Punct(colon) = token else {
            continue;
        };
        let rest = &tokens[at + 1..];
        match (colon.as_char(), colon.spacing(), rest) {
            (':', Spacing::Joint, [second, ..]) if is_punct(second, ':') => {
                positions.next();
            }
            (':', ..) => return Some((&tokens[..at], rest)),
            _ => {}
        }
    }
    None
}

/// The tokens with all groups opened and their delimiters dropped, for searching.
pub(crate) fn leaves(tokens: TokenStream) -> Vec<TokenTree> {
    tokens
        .into_iter()
        .flat_map(|token| match token {
            TokenTree::Group(group) => leaves(group.stream()),
            leaf => vec![leaf],
        })
        .collect()
}

/// The contents of the invisible group around a fragment of a `macro_rules!` macro, such
/// as `$meta:meta`.
pub(crate) fn invisible(token: &TokenTree) -> Option<TokenStream> {
    match token {
        TokenTree::Group(group) if group.delimiter() == Delimiter::None => {
            Some(group.stream())
        }
        _ => None,
    }
}

/// The tokens without the invisible groups around them.
pub(crate) fn ungrouped(tokens: TokenStream) -> Vec<TokenTree> {
    tokens
        .into_iter()
        .flat_map(|token| match invisible(&token) {
            Some(fragment) => ungrouped(fragment),
            None => vec![token],
        })
        .collect()
}

pub(crate) fn is_punct(token: &TokenTree, c: char) -> bool {
    matches!(token, TokenTree::Punct(p) if p.as_char() == c)
}

/// Is the token this identifier, or this keyword?
pub(crate) fn is_ident(token: &TokenTree, word: &str) -> bool {
    matches!(token, TokenTree::Ident(id) if id.to_string() == word)
}

/// Tokens written as source text, for the fixed parts of the expansion.
pub(crate) fn code(source: &str) -> TokenStream {
    source.parse().expect("the macro writes valid tokens")
}

pub(crate) fn stream(tokens: &[TokenTree]) -> TokenStream {
    tokens.iter().cloned().collect()
}

/// The items with a comma after each. In parentheses, it is a tuple for any number
/// of items, one included.
pub(crate) fn comma_list<'a>(
    items: impl IntoIterator<Item = &'a [TokenTree]>,
) -> TokenStream {
    items
        .into_iter()
        .flat_map(|item| [stream(item), code(",")])
        .collect()
}

pub(crate) fn paren(inner: TokenStream) -> TokenStream {
    TokenTree::from(Group::new(Delimiter::Parenthesis, inner)).into()
}

pub(crate) fn brace(inner: TokenStream) -> TokenStream {
    TokenTree::from(Group::new(Delimiter::Brace, inner)).into()
}

/// `<inner>`
pub(crate) fn angle(inner: TokenStream) -> TokenStream {
    TokenStream::from_iter([code("<"), inner, code(">")])
}

/// The same tokens, reported at `span`.
pub(crate) fn located_at(tokens: TokenStream, span: Span) -> TokenStream {
    tokens
        .into_iter()
        .map(|mut token| {
            token.set_span(span);
            token
        })
        .collect()
}
