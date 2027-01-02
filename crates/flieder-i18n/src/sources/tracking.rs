use std::collections::HashSet;
use std::path::Path;

use crate::sources::{self, Definition, Sources, Span};
use crate::{Error, FluentError};

impl Sources {
    pub(crate) const fn is_empty(&self) -> bool {
        self.paths.is_empty()
    }

    pub(crate) fn location(&self, id: &str) -> Option<(&Path, usize)> {
        let key = id.strip_prefix('-').unwrap_or(id);
        let Definition::Pattern { file, line, term } = self.entries.get(key)? else {
            return None;
        };
        if *term != id.starts_with('-') {
            return None;
        }
        Some((self.paths.get(*file)?.as_path(), *line))
    }

    pub(crate) fn function(&mut self, name: &str) {
        self.entries.insert(name.to_owned(), Definition::Function);
    }

    pub(crate) fn resource_error(&self, errors: Vec<FluentError>) -> Error {
        for error in &errors {
            if let FluentError::Overriding { id, .. } = error
                && let Some(Definition::Pattern { file, line, .. }) = self.entries.get(id)
                && let Some(path) = self.paths.get(*file)
            {
                return Error::Resource(errors).at(path, *line);
            }
        }
        Error::Resource(errors)
    }

    fn define(&mut self, id: &str, line: usize, correction: bool) -> Result<(), Error> {
        self.count += 1;
        if self.count > sources::ENTRIES {
            return Err(Error::Limit("entries"));
        }
        // Fluent keys terms, messages and functions by the same unprefixed name.
        let key = id.strip_prefix('-').unwrap_or(id);
        let term = id.starts_with('-');
        let file = self.paths.len();
        let entry = Definition::Pattern { file, line, term };
        match self.entries.insert(key.to_owned(), entry) {
            None => Ok(()),
            Some(Definition::Pattern {
                file: original,
                term: was_term,
                ..
            }) if correction && original != file && was_term == term => Ok(()),
            Some(Definition::Pattern { .. } | Definition::Function) => {
                Err(Error::Duplicate(id.to_owned()))
            }
        }
    }

    pub(crate) fn check(&self, name: &Path, bytes: usize) -> Result<(), Error> {
        sources::check_resource(name, bytes, self.paths.len())
    }

    pub(crate) fn track(
        &mut self,
        path: &Path,
        source: &str,
        correction: bool,
    ) -> Result<Vec<Span>, Error> {
        self.check(path, source.len())?;
        let mut spans = Vec::new();
        let mut length = 0;
        let mut levels = Vec::new();
        let mut attributes = HashSet::new();
        let mut owner = "";
        for (index, line) in source.split_inclusive('\n').enumerate() {
            let number = index + 1;
            if line.starts_with('#') && levels.is_empty() {
                length = 0;
                owner = "";
                continue;
            }
            if levels.is_empty()
                && let Some((key, _)) = line.split_once('=')
            {
                let id = key.trim_end_matches(' ');
                if id.starts_with(|c: char| c.is_ascii_alphabetic() || c == '-') {
                    length = 0;
                    spans.push(Span::new(self.paths.len(), number));
                    owner = id;
                    attributes.clear();
                    self.define(id, number, correction)
                        .map_err(|error| error.at(path, number))?;
                } else if let Some(name) = id.trim_start_matches(' ').strip_prefix('.') {
                    if !attributes.insert(name) {
                        return Err(Error::Duplicate(format!("{owner}.{name}")).at(path, number));
                    }
                    spans.push(Span::new(self.paths.len(), number));
                }
            }
            if !owner.is_empty()
                && let Some(span) = spans.last_mut()
            {
                span.bytes = span.bytes.saturating_add(line.len());
            }
            length += line.len();
            if length > sources::ENTRY_BYTES {
                return Err(Error::Limit("entry size").at(path, number));
            }
            depth(line, &mut levels).map_err(|error| error.at(path, number))?;
        }
        self.paths.push(path.to_owned());
        Ok(spans)
    }
}

impl Span {
    const fn new(file: usize, line: usize) -> Self {
        Self {
            file,
            line,
            bytes: 0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Level {
    Expression,
    Function,
    Variants,
}

// Bound recursion before asking Fluent to parse expressions or nested calls.
fn depth(line: &str, stack: &mut Vec<Level>) -> Result<(), Error> {
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        let expression = matches!(stack.last(), Some(Level::Expression | Level::Function));
        match c {
            '{' => stack.push(Level::Expression),
            '(' if expression => stack.push(Level::Function),
            '-' if expression && chars.peek() == Some(&'>') => {
                if let Some(top) = stack.last_mut() {
                    *top = Level::Variants;
                }
            }
            '"' if expression => {
                while let Some(next) = chars.next() {
                    if next == '"' {
                        break;
                    }
                    if next == '\\' {
                        chars.next();
                    }
                }
            }
            ')' if stack.last() == Some(&Level::Function) => {
                stack.pop();
            }
            '}' => {
                stack.pop();
            }
            _ => {}
        }
        if stack.len() > sources::DEPTH {
            return Err(Error::Limit("nesting depth"));
        }
    }
    Ok(())
}
