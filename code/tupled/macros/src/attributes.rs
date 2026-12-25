//! Attributes, which the expansion has to distribute: some belong on the impl of a
//! clause, some on its function, and some on the generated method.
//!
//! The macro cannot know whether a condition such as `unix` holds. It can only write
//! attributes for both answers, and leave the choice to the compiler.

use std::collections::HashMap;
use std::slice;

use proc_macro::{
    Delimiter, Group, Literal, Punct, Spacing, Span, TokenStream, TokenTree,
};

use crate::parse::plain_name;
use crate::tokens::{code, is_ident, is_punct, paren, split_commas, stream, ungrouped};

/// One attribute and the conditions that it depends on. `#[cfg_attr(unix, inline,
/// must_use)]` is two attributes, each with the condition `unix`.
pub(crate) struct Attribute {
    /// From the outermost `cfg_attr` to the innermost.
    conditions: Vec<Condition>,
    /// The tokens between the brackets: `must_use = "reason"`.
    content: Vec<TokenTree>,
    /// What it asks for if it is a `cfg`.
    cfg: Option<Condition>,
    spans: Spans,
}

/// Where the `#` and the brackets of an attribute are. Lints about an attribute are
/// silent if one of the two comes from a macro.
type Spans = [Span; 2];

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
        spans: Spans,
    ) -> Vec<Self> {
        let content = ungrouped(content);
        let mut cfg = None;
        if let [name, TokenTree::Group(list)] = content.as_slice() {
            let list = Vec::from_iter(list.stream());
            let parts = Vec::from_iter(split_commas(&list));
            // Without an attribute, or without a valid condition, a `cfg_attr` stays as
            // it is. The compiler reports it.
            if let [condition, attributes @ ..] = parts.as_slice()
                && let Some(condition) = Condition::parse(condition)
            {
                if is_ident(name, "cfg") && attributes.is_empty() {
                    cfg = Some(condition);
                } else if is_ident(name, "cfg_attr") && !attributes.is_empty() {
                    let conditions = [conditions, &[condition]].concat();
                    return attributes
                        .iter()
                        .flat_map(|part| Self::parse(stream(part), &conditions, spans))
                        .collect();
                }
            }
        }
        vec![Self {
            conditions: conditions.to_vec(),
            content,
            cfg,
            spans,
        }]
    }

    /// `#[doc = "text"]`
    pub(crate) fn doc(text: &str) -> Self {
        let text = TokenTree::from(Literal::string(text));
        Self {
            conditions: Vec::new(),
            content: code("doc =").into_iter().chain([text]).collect(),
            cfg: None,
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

    /// The attribute as it was written.
    pub(crate) fn to_tokens(&self) -> TokenStream {
        self.written().to_tokens()
    }

    pub(crate) fn is_conditional(&self) -> bool {
        !self.conditions.is_empty()
    }

    /// Only what the compiler decides about the attribute: a `cfg` as it is, and
    /// `cfg_attr(unix, cfg(true))` for `cfg_attr(unix, must_use)`.
    pub(crate) fn decision(&self) -> TokenStream {
        if self.cfg.is_some() {
            return self.to_tokens();
        }
        if !self.is_conditional() {
            return TokenStream::new();
        }
        // With the spans of the original, Clippy would complain about a blank line after
        // it.
        let no_effect = Written {
            content: code("cfg(true)"),
            spans: [Span::call_site(); 2],
        };
        self.with_conditions(no_effect).to_tokens()
    }

    fn written(&self) -> Written {
        self.with_conditions(self.unconditional())
    }

    fn with_conditions(&self, attribute: Written) -> Written {
        self.conditions
            .iter()
            .rfold(attribute, |inside, condition| {
                condition.answered(true, &[inside])
            })
    }

    fn unconditional(&self) -> Written {
        let content = stream(&self.content);
        Written {
            content,
            spans: self.spans,
        }
    }
}

/// An attribute of the expansion.
struct Written {
    /// The tokens between the brackets.
    content: TokenStream,
    spans: Spans,
}

impl Written {
    fn to_tokens(&self) -> TokenStream {
        let mut hash = Punct::new('#', Spacing::Alone);
        let mut brackets = Group::new(Delimiter::Bracket, self.content.clone());
        hash.set_span(self.spans[0]);
        brackets.set_span(self.spans[1]);
        TokenStream::from_iter([TokenTree::from(hash), brackets.into()])
    }
}

/// One condition of a `cfg`, such as `unix` or `feature = "std"`.
#[derive(Clone)]
struct Condition {
    tokens: TokenStream,
    /// Two conditions with the same text have the same answer.
    text: String,
}

impl Condition {
    /// `None` if this is not a valid condition. The compiler reports it where the user
    /// wrote it, and would report it again wherever the macro repeats it.
    fn parse(tokens: &[TokenTree]) -> Option<Self> {
        fn is_condition(tokens: TokenStream) -> bool {
            match ungrouped(tokens).as_slice() {
                [TokenTree::Ident(_)] => true,
                [TokenTree::Ident(_), equals, TokenTree::Literal(value)] => {
                    // `"std"`, `r"std"` or `r#"std"#`
                    is_punct(equals, '=') && value.to_string().starts_with(['"', 'r'])
                }
                [TokenTree::Ident(name), TokenTree::Group(list)] => {
                    let list = Vec::from_iter(list.stream());
                    let mut parts = split_commas(&list).map(stream);
                    match plain_name(name).as_str() {
                        "all" | "any" => parts.all(is_condition),
                        "not" => {
                            parts.next().is_some_and(is_condition)
                                && parts.next().is_none()
                        }
                        // Both are unstable. An unknown one is treated as invalid.
                        name => ["target", "version"].contains(&name),
                    }
                }
                _ => false,
            }
        }
        let tokens = stream(tokens);
        let text = TokenStream::from_iter(ungrouped(tokens.clone())).to_string();
        is_condition(tokens.clone()).then_some(Self { tokens, text })
    }

    /// Attributes for one answer: `cfg_attr(unix, ..)`, or `cfg_attr(not(unix), ..)`.
    fn answered(&self, holds: bool, inside: &[Written]) -> Written {
        let mut list = self.tokens.clone();
        if !holds {
            list = TokenStream::from_iter([code("not"), paren(list)]);
        }
        list.extend(inside.iter().flat_map(|a| [code(","), a.content.clone()]));
        Written {
            content: TokenStream::from_iter([code("cfg_attr"), paren(list)]),
            spans: inside.first().map_or([Span::call_site(); 2], |a| a.spans),
        }
    }
}

/// The answers to conditions on one way through a tree of decisions.
///
/// If an answer is missing, the methods return its condition as the error. They ask in
/// the order of the compiler, which stops at the first `#[cfg(..)]` that does not hold: a
/// later one may be an error on this platform or with this compiler. For the same reason
/// conditions are never put together in one `all(..)`, which is checked as a whole.
struct Answers<'a, 'b> {
    known: HashMap<&'a str, bool>,
    budget: &'b mut usize,
}

impl<'a, 'b> Answers<'a, 'b> {
    fn new(budget: &'b mut usize) -> Self {
        Self {
            known: HashMap::new(),
            budget,
        }
    }

    fn spend(&mut self, cost: usize) {
        *self.budget = self.budget.saturating_sub(cost);
    }

    fn all_hold(&mut self, conditions: &'a [Condition]) -> Result<bool, &'a Condition> {
        for condition in conditions {
            self.spend(1);
            if !*self.known.get(&*condition.text).ok_or(condition)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Do the `#[cfg(..)]` attributes of an item let it exist? Those that do are taken
    /// off the list, so that nobody asks for them again.
    fn is_there(&mut self, item: &mut &'a [Attribute]) -> Result<bool, &'a Condition> {
        while let [attribute, rest @ ..] = *item {
            if let Some(cfg) = &attribute.cfg
                // `cfg_attr(a, cfg(b))` asks for `b` only where `a` holds.
                && self.all_hold(&attribute.conditions)?
                && !self.all_hold(slice::from_ref(cfg))?
            {
                return Ok(false);
            }
            *item = rest;
        }
        Ok(true)
    }

    /// The attributes that `choose` finds, for each combination of answers that it asks
    /// for. It goes on with the `rest` that it left when it asked. `None` if the budget
    /// is spent.
    fn decide<Rest: Copy>(
        &mut self,
        mut rest: Rest,
        choose: &impl Fn(&mut Self, &mut Rest) -> Result<Vec<Written>, &'a Condition>,
    ) -> Option<Vec<Written>> {
        let chosen = choose(self, &mut rest);
        self.spend(chosen.as_ref().map_or(0, Vec::len));
        if *self.budget == 0 {
            return None;
        }
        let open = match chosen {
            Ok(attributes) => return Some(attributes),
            Err(condition) => condition,
        };
        let mut branches = Vec::new();
        for holds in [true, false] {
            self.known.insert(&open.text, holds);
            let inside = self.decide(rest, choose)?;
            if !inside.is_empty() {
                branches.push(open.answered(holds, &inside));
            }
        }
        self.known.remove(&*open.text);
        Some(branches)
    }
}

/// How many conditions the macro looks at, and how many attributes it writes, for one
/// purpose. Every clause with several conditions can double both.
pub(crate) const BUDGET: usize = 1 << 18;

fn is_always_there(item: &[Attribute]) -> bool {
    item.iter().all(|attribute| attribute.cfg.is_none())
}

/// These attributes for as long as `item` is there.
pub(crate) fn while_there(
    item: &[Attribute],
    attributes: &[&Attribute],
    budget: &mut usize,
) -> TokenStream {
    if is_always_there(item) {
        return attributes.iter().map(|a| a.to_tokens()).collect();
    }
    let decided = Answers::new(budget).decide(item, &|answers, rest| {
        Ok(if answers.is_there(rest)? {
            attributes.iter().map(|a| a.written()).collect()
        } else {
            Vec::new()
        })
    });
    match decided {
        Some(decided) => decided.iter().map(Written::to_tokens).collect(),
        // Without budget, they are there without the item too. That leaves out those with
        // a condition of their own, which may be an error where the item is not there.
        None => attributes
            .iter()
            .filter(|a| a.conditions.is_empty())
            .map(|a| a.to_tokens())
            .collect(),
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
    let mut simple = candidates.iter().filter(|(a, _)| a.conditions.is_empty());
    let first_simple = simple.clone().next();
    if let Some((attribute, _)) = simple.find(|(_, item)| is_always_there(item)) {
        return attribute.to_tokens();
    }
    // The candidates that are left, and what is left to ask about the item of the first.
    let start = (candidates.as_slice(), None);
    let decided =
        Answers::new(&mut { BUDGET }).decide(start, &|answers, (left, open)| {
            while let [(attribute, item), others @ ..] = *left {
                let item = open.get_or_insert(*item);
                if answers.is_there(item)? && answers.all_hold(&attribute.conditions)? {
                    return Ok(vec![attribute.unconditional()]);
                }
                (*left, *open) = (others, None);
            }
            Ok(Vec::new())
        });
    match decided {
        Some(decided) => decided.iter().map(Written::to_tokens).collect(),
        // The first one without a condition of its own, even if its clause is not there.
        None => first_simple.map_or_else(TokenStream::new, |(a, _)| a.to_tokens()),
    }
}
