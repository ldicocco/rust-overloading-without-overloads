//! Attributes, which the expansion has to distribute: some belong on the impl of a
//! clause, some on its function, and some on the generated method.

use proc_macro::{
    Delimiter, Group, Literal, Punct, Spacing, Span, TokenStream, TokenTree,
};

use crate::tokens::{
    code, comma_list, is_ident, paren, split_commas, stream, ungrouped,
};

/// One attribute and the conditions that it depends on. `#[cfg_attr(unix, inline,
/// must_use)]` is two attributes, each with the condition `unix`.
pub(crate) struct Attribute {
    /// What a `cfg` accepts. All of them have to hold.
    conditions: Vec<TokenStream>,
    /// The tokens between the brackets: `must_use = "reason"`.
    content: Vec<TokenTree>,
    /// Where `#` and the brackets are. Lints about an attribute are silent if one of the
    /// two comes from a macro.
    spans: [Span; 2],
}

impl Attribute {
    /// The attributes in a list of `#[..]` and `#![..]`.
    pub(crate) fn parse_all(tokens: &[TokenTree]) -> Vec<Self> {
        tokens
            .split_inclusive(|token| matches!(token, TokenTree::Group(_)))
            .flat_map(|attribute| match attribute {
                [hash, .., TokenTree::Group(brackets)] => {
                    let spans = [hash.span(), brackets.span()];
                    Self::parse(brackets.stream(), &[], spans)
                }
                _ => Vec::new(),
            })
            .collect()
    }

    fn parse(
        content: TokenStream,
        conditions: &[TokenStream],
        spans: [Span; 2],
    ) -> Vec<Self> {
        let content = ungrouped(content);
        if let [name, TokenTree::Group(list)] = content.as_slice() {
            let list = Vec::from_iter(list.stream());
            let mut parts = split_commas(&list);
            if let (true, Some(condition)) = (is_ident(name, "cfg_attr"), parts.next())
            {
                let conditions = [conditions, &[stream(condition)]].concat();
                return parts
                    .flat_map(|part| Self::parse(stream(part), &conditions, spans))
                    .collect();
            }
        }
        vec![Self {
            conditions: conditions.to_vec(),
            content,
            spans,
        }]
    }

    /// `#[doc = "text"]`
    pub(crate) fn doc(text: &str) -> Self {
        let text = TokenTree::from(Literal::string(text));
        Self {
            conditions: Vec::new(),
            content: code("doc =").into_iter().chain([text]).collect(),
            spans: [Span::call_site(); 2],
        }
    }

    pub(crate) fn is(&self, name: &str) -> bool {
        self.content.first().is_some_and(|t| is_ident(t, name))
    }

    /// The condition under which this attribute lets its item exist, if it is a `cfg`.
    pub(crate) fn as_cfg(&self) -> Option<TokenStream> {
        let [name, TokenTree::Group(list)] = self.content.as_slice() else {
            return None;
        };
        let list = Vec::from_iter(list.stream());
        let condition = split_commas(&list)
            .next()
            .filter(|_| is_ident(name, "cfg"))?;
        Some(if self.conditions.is_empty() {
            stream(condition)
        } else {
            // `cfg_attr(a, cfg(b))` asks for `b` only where `a` holds.
            predicate("any", &[not(all(&self.conditions)), stream(condition)])
        })
    }

    /// The attribute as it was written.
    pub(crate) fn to_tokens(&self) -> TokenStream {
        self.to_tokens_if(&[])
    }

    /// The attribute, with more conditions.
    pub(crate) fn to_tokens_if(&self, conditions: &[TokenStream]) -> TokenStream {
        let conditions = [&self.conditions, conditions].concat();
        let content = stream(&self.content);
        let content = if conditions.is_empty() {
            content
        } else {
            let list = TokenStream::from_iter([all(&conditions), code(","), content]);
            TokenStream::from_iter([code("cfg_attr"), paren(list)])
        };
        let mut hash = Punct::new('#', Spacing::Alone);
        let mut brackets = Group::new(Delimiter::Bracket, content);
        hash.set_span(self.spans[0]);
        brackets.set_span(self.spans[1]);
        TokenStream::from_iter([TokenTree::from(hash), brackets.into()])
    }
}

/// The first attribute called `name` that is there when the program is compiled, of
/// several lists that each have conditions of their own.
pub(crate) fn first_of<'a>(
    name: &str,
    lists: impl IntoIterator<Item = (&'a [Attribute], &'a [TokenStream])>,
) -> TokenStream {
    let mut tokens = TokenStream::new();
    // Not if an earlier one is there already.
    let mut no_earlier = Vec::new();
    for (list, conditions) in lists {
        for attribute in list.iter().filter(|attribute| attribute.is(name)) {
            tokens.extend(attribute.to_tokens_if(&[conditions, &no_earlier].concat()));
            let own = [&attribute.conditions, conditions].concat();
            if own.is_empty() {
                return tokens;
            }
            no_earlier.push(not(all(&own)));
        }
    }
    tokens
}

fn all(conditions: &[TokenStream]) -> TokenStream {
    predicate("all", conditions)
}

fn not(condition: TokenStream) -> TokenStream {
    predicate("not", &[condition])
}

/// `name(condition, ..)`
fn predicate(name: &str, conditions: &[TokenStream]) -> TokenStream {
    let conditions: Vec<Vec<TokenTree>> = conditions
        .iter()
        .map(|condition| Vec::from_iter(condition.clone()))
        .collect();
    let list = comma_list(conditions.iter().map(Vec::as_slice));
    TokenStream::from_iter([code(name), paren(list)])
}
