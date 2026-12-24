//! Takes an `impl` block apart, as far as the macro has to understand it: names,
//! arguments and results. Everything else stays a list of tokens.

use proc_macro::{Delimiter, Group, Ident, Span, TokenStream, TokenTree};

use crate::attributes::Attribute;
use crate::tokens::{Angles, Error, is_ident, is_punct, split_colon, split_commas};

/// An inherent `impl` block.
pub(crate) struct ImplBlock<'a> {
    pub(crate) attributes: Vec<Attribute>,
    /// Everything before the body, attributes included.
    pub(crate) header: &'a [TokenTree],
    /// The contents of `<...>` after `impl`.
    pub(crate) generics: &'a [TokenTree],
    pub(crate) self_ty: &'a [TokenTree],
    /// What follows `where`.
    pub(crate) predicates: &'a [TokenTree],
    pub(crate) body: &'a Group,
}

impl<'a> ImplBlock<'a> {
    pub(crate) fn parse(tokens: &'a [TokenTree]) -> Result<Self, Error> {
        let mut cursor = Cursor(tokens);
        let attributes = Attribute::parse_all(cursor.attributes());
        cursor.next_if(|t| is_ident(t, "impl")).ok_or_else(|| {
            cursor.error("#[overloads] goes on an inherent `impl` block")
        })?;
        let generics = cursor.generics()?;
        // What is left is the type, then the body of the block.
        let Some((TokenTree::Group(body), target)) = cursor.0.split_last() else {
            return Err(
                cursor.error("expected a type and the body of the `impl` block")
            );
        };
        let (self_ty, predicates) = split_where(target);
        if let Some(keyword) = trait_for(self_ty) {
            let message = "#[overloads] works on inherent impls, not trait impls";
            return Err(Error::new(message, keyword.span()));
        }
        Ok(Self {
            attributes,
            header: &tokens[..tokens.len() - 1],
            generics,
            self_ty,
            predicates,
            body,
        })
    }

    /// The last name in the path of the type: `Stack` for `module::Stack<T>`.
    pub(crate) fn type_name(&self) -> Result<String, Error> {
        fn last_name(ty: impl IntoIterator<Item = TokenTree>) -> Option<String> {
            ty.into_iter()
                .take_while(|t| !is_punct(t, '<'))
                .filter_map(|t| match t {
                    TokenTree::Ident(id) => Some(plain_name(&id)),
                    // A `$t:ty` of a `macro_rules!` macro.
                    TokenTree::Group(group) => last_name(group.stream()),
                    _ => None,
                })
                .last()
        }
        last_name(self.self_ty.iter().cloned()).ok_or_else(|| {
            Error::new("cannot find the name of the type", self.body.span_open())
        })
    }
}

/// The `for` of `impl Trait for Type`, and not that of a type `for<'a> fn(&'a T)`.
fn trait_for(self_ty: &[TokenTree]) -> Option<&TokenTree> {
    let mut angles = Angles::default();
    let at = self_ty
        .iter()
        .position(|t| angles.outside(t) && is_ident(t, "for"))?;
    match &self_ty[at..] {
        [_, open, tick, ..] if is_punct(open, '<') && is_punct(tick, '\'') => None,
        _ => self_ty.get(at),
    }
}

/// Split the body of an `impl` block into the attributes at its start, such as
/// `#![allow(..)]`, and its items.
pub(crate) fn split_body(
    body: &[TokenTree],
) -> Result<(&[TokenTree], Vec<Item<'_>>), Error> {
    let mut cursor = Cursor(body);
    let attributes = cursor.inner_attributes();
    let mut items = Vec::new();
    while !cursor.0.is_empty() {
        items.push(Item::parse(&mut cursor)?);
    }
    Ok((attributes, items))
}

/// One item of an `impl` block.
pub(crate) enum Item<'a> {
    Method(Method<'a>),
    /// Constants, macro calls and whatever else there is.
    Other(&'a [TokenTree]),
}

impl<'a> Item<'a> {
    fn parse(cursor: &mut Cursor<'a>) -> Result<Self, Error> {
        let start = cursor.0;
        if let Some(method) = Method::parse(cursor)? {
            return Ok(Self::Method(method));
        }
        *cursor = Cursor(start);
        // Other items end with `;` or a block. A constant whose value has a block in it
        // becomes two items, which does no harm: they stay together.
        let end = start
            .iter()
            .position(|t| is_punct(t, ';') || is_block(t))
            .map_or(start.len(), |last| last + 1);
        Ok(Self::Other(cursor.split_to(end)))
    }
}

/// A function of an `impl` block.
pub(crate) struct Method<'a> {
    /// All of its tokens, which are emitted unchanged if it is not overloaded.
    pub(crate) tokens: &'a [TokenTree],
    /// Attributes, including doc comments.
    pub(crate) attributes: Vec<Attribute>,
    /// What its `#[cfg(..)]` attributes ask for.
    pub(crate) conditions: Vec<TokenStream>,
    pub(crate) visibility: &'a [TokenTree],
    /// `const`, `async`, `unsafe` and `extern "C"`.
    pub(crate) qualifiers: &'a [TokenTree],
    pub(crate) name: &'a Ident,
    /// The contents of `<...>` after the name.
    pub(crate) generics: &'a [TokenTree],
    /// `&self`, `mut self`, `self: Box<Self>`, ...
    pub(crate) receiver: Option<Vec<TokenTree>>,
    /// The arguments after the receiver.
    pub(crate) arguments: Vec<Argument>,
    /// The type after `->`.
    pub(crate) output: Option<&'a [TokenTree]>,
    /// What follows `where`.
    pub(crate) predicates: &'a [TokenTree],
    pub(crate) body: &'a TokenTree,
}

/// `pattern: ty`
pub(crate) struct Argument {
    pub(crate) pattern: Vec<TokenTree>,
    pub(crate) ty: Vec<TokenTree>,
}

impl<'a> Method<'a> {
    /// `None` if the next item is not a function.
    fn parse(cursor: &mut Cursor<'a>) -> Result<Option<Self>, Error> {
        let start = cursor.0;
        let attributes = cursor.attributes();
        let visibility = cursor.visibility();
        let qualifiers = cursor.qualifiers();
        if cursor.next_if(|t| is_ident(t, "fn")).is_none() {
            return Ok(None);
        }
        let Some(TokenTree::Ident(name)) = cursor.next() else {
            return Err(cursor.error("expected the name of a method"));
        };
        let generics = cursor.generics()?;
        let Some(TokenTree::Group(parameters)) = cursor.next() else {
            return Err(Error::new(
                "expected the arguments of the method",
                name.span(),
            ));
        };
        let (receiver, arguments) = split_receiver(parameters.stream())?;

        // `-> Type` and `where predicates`, both optional, then the body.
        let mut angles = Angles::default();
        let signature = cursor
            .0
            .iter()
            .position(|t| angles.outside(t) && is_block(t))
            .map(|body| cursor.split_to(body));
        let (Some(signature), Some(body)) = (signature, cursor.next()) else {
            return Err(Error::new("expected the body of the method", name.span()));
        };
        let (arrow_and_output, predicates) = split_where(signature);
        let attributes = Attribute::parse_all(attributes);
        Ok(Some(Self {
            tokens: &start[..start.len() - cursor.0.len()],
            conditions: attributes.iter().filter_map(Attribute::as_cfg).collect(),
            attributes,
            visibility,
            qualifiers,
            name,
            generics,
            receiver,
            arguments,
            // Without the two tokens of `->`.
            output: arrow_and_output.get(2..),
            predicates,
            body,
        }))
    }

    /// The receiver as a caller sees it: without the `mut` of `mut self`.
    pub(crate) fn plain_receiver(&self) -> Option<&[TokenTree]> {
        match self.receiver.as_deref()? {
            [first, rest @ ..] if is_ident(first, "mut") => Some(rest),
            receiver => Some(receiver),
        }
    }
}

fn split_receiver(
    parameters: TokenStream,
) -> Result<(Option<Vec<TokenTree>>, Vec<Argument>), Error> {
    let parameters = Vec::from_iter(parameters);
    let mut parameters = split_commas(&parameters).peekable();
    let receiver = parameters.next_if(|first| {
        // Only before the colon: an argument may have the type `self::Kind`.
        let pattern = split_colon(first).map_or(*first, |(pattern, _)| pattern);
        pattern.iter().any(|t| is_ident(t, "self"))
    });
    let arguments = parameters
        .map(|parameter| match split_colon(parameter) {
            Some((pattern, ty)) => Ok(Argument {
                pattern: pattern.to_vec(),
                ty: ty.to_vec(),
            }),
            None => Err(Cursor(parameter).error("expected `pattern: Type`")),
        })
        .collect::<Result<_, _>>()?;
    Ok((receiver.map(<[_]>::to_vec), arguments))
}

/// The name without the `r#` of a raw identifier, to build another name from it.
pub(crate) fn plain_name(name: &Ident) -> String {
    name.to_string().replace("r#", "")
}

/// Split `Type where predicates`, without the keyword.
fn split_where(tokens: &[TokenTree]) -> (&[TokenTree], &[TokenTree]) {
    let mut parts = tokens.splitn(2, |t| is_ident(t, "where"));
    let mut next = || parts.next().unwrap_or_default();
    (next(), next())
}

/// Is the token `{ ... }`? A `$body:block` of a `macro_rules!` macro is one too, in a
/// group without delimiters.
fn is_block(token: &TokenTree) -> bool {
    let TokenTree::Group(group) = token else {
        return false;
    };
    match group.delimiter() {
        Delimiter::Brace => true,
        Delimiter::None => {
            let mut inner = group.stream().into_iter();
            inner.next().is_some_and(|t| is_block(&t)) && inner.next().is_none()
        }
        _ => false,
    }
}

/// The tokens that are not parsed yet.
struct Cursor<'a>(&'a [TokenTree]);

impl<'a> Cursor<'a> {
    fn next(&mut self) -> Option<&'a TokenTree> {
        let (first, rest) = self.0.split_first()?;
        self.0 = rest;
        Some(first)
    }

    fn next_if(
        &mut self,
        wanted: impl FnOnce(&TokenTree) -> bool,
    ) -> Option<&'a TokenTree> {
        self.0.first().filter(|t| wanted(t))?;
        self.next()
    }

    /// Consume `len` tokens.
    fn split_to(&mut self, len: usize) -> &'a [TokenTree] {
        let (first, rest) = self.0.split_at(len);
        self.0 = rest;
        first
    }

    /// An error at the next token, or at the attribute if there is none.
    fn error(&self, message: &str) -> Error {
        let span = self.0.first().map_or_else(Span::call_site, TokenTree::span);
        Error::new(message, span)
    }

    /// `#[...]`, any number of times.
    fn attributes(&mut self) -> &'a [TokenTree] {
        let count = self
            .0
            .chunks_exact(2)
            .take_while(|pair| {
                matches!(pair, [hash, TokenTree::Group(_)] if is_punct(hash, '#'))
            })
            .count();
        self.split_to(2 * count)
    }

    /// `#![...]`, any number of times.
    fn inner_attributes(&mut self) -> &'a [TokenTree] {
        let count = self
            .0
            .chunks_exact(3)
            .take_while(|three| {
                matches!(three, [hash, bang, TokenTree::Group(_)]
                    if is_punct(hash, '#') && is_punct(bang, '!'))
            })
            .count();
        self.split_to(3 * count)
    }

    /// `pub`, `pub(crate)`, ... or nothing.
    fn visibility(&mut self) -> &'a [TokenTree] {
        let len = match self.0 {
            [public, TokenTree::Group(scope), ..]
                if is_ident(public, "pub")
                    && scope.delimiter() == Delimiter::Parenthesis =>
            {
                2
            }
            [public, ..] if is_ident(public, "pub") => 1,
            // A `$vis:vis` of a `macro_rules!` macro, which may be empty.
            [TokenTree::Group(any), ..] if any.delimiter() == Delimiter::None => 1,
            _ => 0,
        };
        self.split_to(len)
    }

    /// The keywords before `fn`, and the string of `extern "C"`.
    fn qualifiers(&mut self) -> &'a [TokenTree] {
        let keywords = ["const", "async", "unsafe", "extern"];
        let len = self
            .0
            .iter()
            .take_while(|t| {
                matches!(t, TokenTree::Literal(_))
                    || keywords.iter().any(|keyword| is_ident(t, keyword))
            })
            .count();
        self.split_to(len)
    }

    /// `<...>`, or nothing. The result is what is inside.
    fn generics(&mut self) -> Result<&'a [TokenTree], Error> {
        if !self.0.first().is_some_and(|t| is_punct(t, '<')) {
            return Ok(&[]);
        }
        let mut angles = Angles::default();
        let close = self
            .0
            .iter()
            .position(|t| angles.outside(t) && is_punct(t, '>'))
            .ok_or_else(|| self.error("unclosed `<`"))?;
        Ok(&self.split_to(close + 1)[1..close])
    }
}
