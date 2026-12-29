//! Resource limits for named Fluent inputs.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::{Error, FluentError};

/// Maximum UTF-8 bytes per input.
pub const FILE_BYTES: usize = 512 * 1024;
/// Maximum UTF-8 bytes in one formatted value.
pub const TEXT_BYTES: usize = 64 * 1024;
/// Maximum resources in a language pack, including corrections.
pub const FILES: usize = 64;
/// Maximum definitions, including terms and replacements.
pub const ENTRIES: usize = 20_000;
/// Maximum source bytes in one entry.
pub const ENTRY_BYTES: usize = 8 * 1024;
/// Maximum nested placeables and function calls.
pub const DEPTH: usize = 16;
/// Maximum number of additional catalogues in a fallback chain.
pub const FALLBACKS: usize = 8;
/// Maximum number of independent extension namespaces in a set.
pub const EXTENSIONS: usize = 128;
/// Maximum combined FTL bytes across active and inactive extensions.
pub const EXTENSION_BYTES: usize = 16 * 1024 * 1024;
/// Maximum bytes in an extension locale tag or diagnostic resource name.
pub const NAME_BYTES: usize = 256;

pub(super) fn check_resource(path: &Path, bytes: usize, count: usize) -> Result<(), Error> {
    if count >= FILES {
        return Err(Error::Limit("files").at(path, 1));
    }
    if bytes > FILE_BYTES {
        return Err(Error::Limit("file size").at(path, 1));
    }
    Ok(())
}

#[derive(Default)]
pub(crate) struct Sources {
    paths: Vec<PathBuf>,
    entries: HashMap<String, Definition>,
    count: usize,
}

enum Definition {
    Function,
    Pattern {
        file: usize,
        line: usize,
        term: bool,
    },
}

impl Sources {
    pub(super) const fn is_empty(&self) -> bool {
        self.paths.is_empty()
    }

    pub(super) fn location(&self, id: &str) -> Option<(&Path, usize)> {
        let key = id.strip_prefix('-').unwrap_or(id);
        let Definition::Pattern { file, line, term } = self.entries.get(key)? else {
            return None;
        };
        if *term != id.starts_with('-') {
            return None;
        }
        Some((self.paths.get(*file)?.as_path(), *line))
    }

    pub(super) fn function(&mut self, name: &str) {
        self.entries.insert(name.to_owned(), Definition::Function);
    }

    pub(super) fn resource_error(&self, errors: Vec<FluentError>) -> Error {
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
        if self.count > ENTRIES {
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

    pub(super) fn check(&self, name: &Path, bytes: usize) -> Result<(), Error> {
        check_resource(name, bytes, self.paths.len())
    }

    pub(super) fn track(
        &mut self,
        path: &Path,
        source: &str,
        correction: bool,
    ) -> Result<(), Error> {
        self.check(path, source.len())?;
        let mut length = 0;
        let mut levels = Vec::new();
        let mut attributes = HashSet::new();
        let mut owner = "";
        for (index, line) in source.split_inclusive('\n').enumerate() {
            let number = index + 1;
            if line.starts_with('#') && levels.is_empty() {
                length = 0;
                continue;
            }
            if levels.is_empty()
                && let Some((key, _)) = line.split_once('=')
            {
                let id = key.trim_end_matches(' ');
                if id.starts_with(|c: char| c.is_ascii_alphabetic() || c == '-') {
                    length = 0;
                    owner = id;
                    attributes.clear();
                    self.define(id, number, correction)
                        .map_err(|error| error.at(path, number))?;
                } else if let Some(name) = id.trim_start_matches(' ').strip_prefix('.')
                    && !attributes.insert(name)
                {
                    return Err(Error::Duplicate(format!("{owner}.{name}")).at(path, number));
                }
            }
            length += line.len();
            if length > ENTRY_BYTES {
                return Err(Error::Limit("entry size").at(path, number));
            }
            depth(line, &mut levels).map_err(|error| error.at(path, number))?;
        }
        self.paths.push(path.to_owned());
        Ok(())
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
        if stack.len() > DEPTH {
            return Err(Error::Limit("nesting depth"));
        }
    }
    Ok(())
}
