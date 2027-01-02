use std::collections::HashMap;
use std::slice::Iter;

use fluent_bundle::FluentResource;
use fluent_syntax::ast::{self, Entry};

use super::reference::{self, Reference};
use crate::Error;
use crate::sources::{self, Expansion, Sources, Span};

pub(super) struct Definition {
    value: Option<Pattern>,
    attributes: HashMap<String, Pattern>,
}

struct Pattern {
    span: Span,
    references: Vec<Reference>,
}

impl Pattern {
    fn new(span: Span, value: &ast::Pattern<&str>) -> Self {
        Self {
            span,
            references: reference::collect(value),
        }
    }
}

#[derive(Clone, Copy)]
struct Target<'a> {
    id: &'a str,
    attribute: Option<&'a str>,
    pattern: &'a Pattern,
}

impl Target<'_> {
    fn name(self) -> String {
        self.attribute
            .map_or_else(|| self.id.to_owned(), |name| format!("{}.{name}", self.id))
    }

    fn error(self, sources: &Sources, error: Error) -> Error {
        if let Some(path) = sources.paths.get(self.pattern.span.file) {
            error.at(path, self.pattern.span.line)
        } else {
            error
        }
    }
}

enum Visit {
    Active,
    Measured(usize),
}

struct Frame<'a> {
    target: Target<'a>,
    remaining: Iter<'a, Reference>,
    bytes: usize,
}

impl<'a> Frame<'a> {
    fn new(target: Target<'a>) -> Self {
        Self {
            target,
            remaining: target.pattern.references.iter(),
            bytes: target.pattern.span.bytes,
        }
    }
}

impl Expansion {
    pub(crate) fn record(
        &mut self,
        resource: &FluentResource,
        spans: Vec<Span>,
    ) -> Result<(), Error> {
        let mut spans = spans.into_iter();
        for entry in resource.entries() {
            let (id, value, attributes) = match entry {
                Entry::Message(message) => (
                    message.id.name.to_owned(),
                    message.value.as_ref(),
                    &message.attributes,
                ),
                Entry::Term(term) => (
                    format!("-{}", term.id.name),
                    Some(&term.value),
                    &term.attributes,
                ),
                Entry::Comment(_)
                | Entry::GroupComment(_)
                | Entry::ResourceComment(_)
                | Entry::Junk { .. } => continue,
            };
            // A message without a value still has its own header before its attributes.
            let span = spans.next().ok_or(Error::Limit("pattern spans"))?;
            let value = value.map(|pattern| Pattern::new(span, pattern));
            let mut fields = HashMap::with_capacity(attributes.len());
            for attribute in attributes {
                let span = spans.next().ok_or(Error::Limit("attribute spans"))?;
                fields.insert(
                    attribute.id.name.to_owned(),
                    Pattern::new(span, &attribute.value),
                );
            }
            self.entries.insert(
                id,
                Definition {
                    value,
                    attributes: fields,
                },
            );
        }
        Ok(())
    }

    fn resolve<'a>(&'a self, reference: &'a Reference) -> Option<Target<'a>> {
        let entry = self.entries.get(&reference.id)?;
        let attribute = reference.attribute.as_deref();
        let pattern = match attribute {
            Some(name) => entry.attributes.get(name)?,
            None => entry.value.as_ref()?,
        };
        Some(Target {
            id: &reference.id,
            attribute,
            pattern,
        })
    }

    pub(crate) fn label(&mut self, id: &'static str, bytes: usize) {
        self.labels.insert(id, bytes);
    }

    pub(crate) fn check(self, sources: &Sources) -> Result<(), Error> {
        let mut visits = HashMap::with_capacity(self.entries.len());
        let mut stack = Vec::new();
        for (id, entry) in &self.entries {
            let value = entry.value.iter().map(|pattern| (None, pattern));
            let fields = entry
                .attributes
                .iter()
                .map(|(name, pattern)| (Some(name.as_str()), pattern));
            for (attribute, pattern) in value.chain(fields) {
                if visits.contains_key(&pattern.span) {
                    continue;
                }
                let target = Target {
                    id,
                    attribute,
                    pattern,
                };
                visits.insert(pattern.span, Visit::Active);
                stack.push(Frame::new(target));
                self.measure(&mut stack, sources, &mut visits)?;
            }
        }
        Ok(())
    }

    fn measure<'a>(
        &'a self,
        stack: &mut Vec<Frame<'a>>,
        sources: &Sources,
        visits: &mut HashMap<Span, Visit>,
    ) -> Result<(), Error> {
        // A pattern on the stack is active. Only complete totals can be reused.
        while let Some(frame) = stack.last_mut() {
            if let Some(reference) = frame.remaining.next() {
                let Some(next) = self.resolve(reference) else {
                    if reference.attribute.is_none()
                        && let Some(bytes) = self.labels.get(reference.id.as_str())
                    {
                        frame.bytes = frame.bytes.saturating_add(*bytes);
                    }
                    continue;
                };
                match visits.get(&next.pattern.span) {
                    Some(Visit::Active) => {
                        return Err(next.error(sources, Error::ReferenceCycle { id: next.name() }));
                    }
                    Some(Visit::Measured(bytes)) => {
                        frame.bytes = frame.bytes.saturating_add(*bytes);
                    }
                    None => {
                        visits.insert(next.pattern.span, Visit::Active);
                        stack.push(Frame::new(next));
                    }
                }
            } else {
                let target = frame.target;
                let bytes = frame.bytes;
                stack.pop();
                if bytes > sources::EXPANDED_BYTES {
                    return Err(target.error(
                        sources,
                        Error::ExpansionLimit {
                            id: target.name(),
                            bytes,
                        },
                    ));
                }
                visits.insert(target.pattern.span, Visit::Measured(bytes));
                if let Some(parent) = stack.last_mut() {
                    parent.bytes = parent.bytes.saturating_add(bytes);
                }
            }
        }
        Ok(())
    }
}
