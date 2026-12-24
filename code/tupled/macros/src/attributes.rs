//! Attributes, which the expansion has to distribute: some belong on the impl of a
//! clause, some on its function, and some on the generated method.

use std::rc::Rc;

use proc_macro::{
    Delimiter, Group, Literal, Punct, Spacing, Span, TokenStream, TokenTree,
};

use crate::tokens::{
    code, is_ident, located_at, paren, split_commas, stream, ungrouped,
};

/// One attribute and the conditions that it depends on. `#[cfg_attr(unix, inline,
/// must_use)]` is two attributes, each with the condition `unix`.
pub(crate) struct Attribute {
    /// From the outermost `cfg_attr` to the innermost.
    conditions: Vec<Condition>,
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
        conditions: &[Condition],
        spans: [Span; 2],
    ) -> Vec<Self> {
        let content = ungrouped(content);
        if let [name, TokenTree::Group(list)] = content.as_slice()
            && is_ident(name, "cfg_attr")
        {
            let list = Vec::from_iter(list.stream());
            let parts = Vec::from_iter(split_commas(&list));
            // One without a condition or an attribute stays as it is. The compiler
            // reports it.
            if let [condition, attributes @ ..] = parts.as_slice()
                && !attributes.is_empty()
            {
                let conditions = [conditions, &[Condition::new(condition)]].concat();
                return attributes
                    .iter()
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

    /// Whether this is documentation of the method: a text, or a setting such as
    /// `doc(alias = "..")`. A setting with a condition stays with its clause, because
    /// `cfg_attr(docsrs, doc(cfg(..)))` would be wrong about the other clauses.
    pub(crate) fn is_documentation(&self) -> bool {
        let setting = matches!(self.content.get(1), Some(TokenTree::Group(_)));
        self.is("doc") && (self.conditions.is_empty() || !setting)
    }

    /// What the attribute asks for if it is a `cfg`.
    fn as_cfg(&self) -> Option<Condition> {
        if let [name, TokenTree::Group(list)] = self.content.as_slice()
            && is_ident(name, "cfg")
        {
            let list = Vec::from_iter(list.stream());
            return split_commas(&list).next().map(Condition::new);
        }
        None
    }

    /// The attribute as it was written.
    pub(crate) fn to_tokens(&self) -> TokenStream {
        self.to_tokens_if(&Presence::always())
    }

    /// The attribute, if what it belongs to is there.
    pub(crate) fn to_tokens_if(&self, owner: &Presence) -> TokenStream {
        let cases = Presence::from_cases(owner.there.clone()).only_if(&self.conditions);
        self.to_tokens_in(&cases.there)
    }

    /// The attribute once for each case, in a `cfg_attr` for each condition of the case.
    /// The compiler looks at the next condition only if the one before it holds.
    fn to_tokens_in(&self, cases: &[Case]) -> TokenStream {
        let content_in = |case: &Case| {
            case.iter()
                .rfold(stream(&self.content), |content, (condition, holds)| {
                    let list = [condition.to_tokens(*holds), code(","), content];
                    let nested =
                        [code("cfg_attr"), paren(TokenStream::from_iter(list))];
                    // An error in the condition is reported where the condition is.
                    located_at(TokenStream::from_iter(nested), condition.span())
                })
        };
        cases
            .iter()
            .flat_map(|case| {
                let mut hash = Punct::new('#', Spacing::Alone);
                let mut brackets = Group::new(Delimiter::Bracket, content_in(case));
                hash.set_span(self.spans[0]);
                brackets.set_span(self.spans[1]);
                [TokenTree::from(hash), brackets.into()]
            })
            .collect()
    }
}

/// One condition of a `cfg`, such as `unix` or `feature = "std"`.
#[derive(Clone)]
struct Condition {
    tokens: TokenStream,
    /// For comparing it with others.
    text: Rc<str>,
}

impl Condition {
    fn new(tokens: &[TokenTree]) -> Self {
        let tokens = stream(tokens);
        let text = tokens.to_string().into();
        Self { tokens, text }
    }

    fn to_tokens(&self, holds: bool) -> TokenStream {
        let tokens = self.tokens.clone();
        if holds {
            tokens
        } else {
            TokenStream::from_iter([code("not"), paren(tokens)])
        }
    }

    fn span(&self) -> Span {
        let first = self.tokens.clone().into_iter().next();
        first.map_or_else(Span::call_site, |token| token.span())
    }
}

/// Conditions, in the order in which the compiler looks at them, and whether each holds.
type Case = Vec<(Condition, bool)>;

/// The cases with one more condition, without those that it contradicts.
fn narrow(cases: &[Case], condition: &Condition, holds: bool) -> Vec<Case> {
    cases
        .iter()
        .filter_map(|case| {
            match case.iter().find(|(known, _)| known.text == condition.text) {
                Some((_, known)) => (*known == holds).then(|| case.clone()),
                None => Some([&case[..], &[(condition.clone(), holds)]].concat()),
            }
        })
        .collect()
}

/// When something is there, and when not: the two kinds of leaves of a tree of
/// decisions. Exactly one of all these cases applies.
///
/// The order of the conditions matters. The compiler stops at the first `#[cfg(..)]` that
/// does not hold, and a later one may be an error on this platform or with this compiler.
/// So conditions are never put together in one `all(..)`, which it would check as a whole.
pub(crate) struct Presence {
    there: Vec<Case>,
    gone: Vec<Case>,
}

/// Each condition can double the cases. With more than this, `None` instead of a slow
/// compiler.
const MAX_CASES: usize = 1024;

impl Presence {
    fn always() -> Self {
        Self::from_cases(vec![Case::new()])
    }

    fn from_cases(there: Vec<Case>) -> Self {
        let gone = Vec::new();
        Self { there, gone }
    }

    /// When an item with these attributes is there. Too many cases count as always.
    pub(crate) fn of_item(attributes: &[Attribute]) -> Self {
        Self::always()
            .and_item(attributes)
            .unwrap_or_else(Self::always)
    }

    fn is_always(&self) -> bool {
        self.there.iter().any(Vec::is_empty)
    }

    /// Only where all these conditions hold, one after the other.
    fn only_if(mut self, conditions: &[Condition]) -> Self {
        for condition in conditions {
            self.gone.extend(narrow(&self.there, condition, false));
            self.there = narrow(&self.there, condition, true);
        }
        self
    }

    /// Only where the `#[cfg(..)]` attributes of an item let it exist.
    fn and_item(self, attributes: &[Attribute]) -> Option<Self> {
        attributes
            .iter()
            .filter_map(|attribute| Some((&attribute.conditions, attribute.as_cfg()?)))
            .try_fold(self, |Self { there, gone }, (conditions, cfg)| {
                // `cfg_attr(a, cfg(b))` asks for `b` only where `a` holds.
                let asked = Self::from_cases(there).only_if(conditions);
                let mut answered = Self::from_cases(asked.there).only_if(&[cfg]);
                answered.there.extend(asked.gone);
                answered.gone.extend(gone);
                let cases = answered.there.len() + answered.gone.len();
                (cases <= MAX_CASES).then_some(answered)
            })
    }
}

/// One attribute called `name` out of those of several items, each of which may not be
/// there: one that is always there, or else the first that is. Two at once would be an
/// error in a future version of Rust.
pub(crate) fn one_of<'a>(
    name: &str,
    items: impl IntoIterator<Item = &'a [Attribute]>,
) -> TokenStream {
    let candidates: Vec<(&Attribute, &[Attribute])> = items
        .into_iter()
        .flat_map(|item| item.iter().map(move |attribute| (attribute, item)))
        .filter(|(attribute, _)| attribute.is(name))
        .collect();
    let unconditional = || candidates.iter().filter(|(a, _)| a.conditions.is_empty());
    let always = unconditional().find(|(_, item)| Presence::of_item(item).is_always());
    if let Some((attribute, _)) = always {
        return attribute.to_tokens();
    }
    // Each candidate is for the cases that the ones before it left open.
    let mut tokens = TokenStream::new();
    let mut open = Presence::always().there;
    for (attribute, item) in &candidates {
        let presence = Presence::from_cases(open)
            .and_item(item)
            .map(|presence| presence.only_if(&attribute.conditions))
            .filter(|presence| presence.gone.len() <= MAX_CASES);
        let Some(Presence { there, gone }) = presence else {
            // Too many cases. The first attribute without conditions of its own applies,
            // even if its clause is not there.
            let first = unconditional().next();
            return first.map(|(a, _)| a.to_tokens()).into_iter().collect();
        };
        tokens.extend(attribute.to_tokens_in(&there));
        open = gone;
    }
    tokens
}
