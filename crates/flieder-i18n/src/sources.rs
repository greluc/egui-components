//! Resource limits for named Fluent inputs.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::Error;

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

#[derive(Default)]
pub(crate) struct Sources {
    paths: Vec<PathBuf>,
    entries: HashMap<String, Definition>,
    count: usize,
}

struct Definition {
    file: usize,
    line: usize,
}

impl Sources {
    pub(super) const fn is_empty(&self) -> bool {
        self.paths.is_empty()
    }

    pub(super) fn location(&self, id: &str) -> Option<(&Path, usize)> {
        let entry = self.entries.get(id)?;
        Some((self.paths.get(entry.file)?.as_path(), entry.line))
    }

    pub(super) fn check(&self, name: &Path, bytes: usize) -> Result<(), Error> {
        if self.paths.len() >= FILES {
            return Err(Error::Limit("files").at(name, 1));
        }
        if bytes > FILE_BYTES {
            return Err(Error::Limit("file size").at(name, 1));
        }
        Ok(())
    }

    pub(super) fn track(
        &mut self,
        path: &Path,
        source: &str,
        correction: bool,
    ) -> Result<(), Error> {
        self.check(path, source.len())?;
        let mut local = HashSet::new();
        let mut length = 0;
        let mut levels = Vec::new();
        for (index, line) in source.split_inclusive('\n').enumerate() {
            let number = index + 1;
            if line.starts_with('#') && levels.is_empty() {
                length = 0;
                continue;
            }
            if line.starts_with(|c: char| c.is_ascii_alphabetic() || c == '-')
                && levels.is_empty()
                && let Some((id, _)) = line.split_once('=')
            {
                let id = id.trim_end();
                length = 0;
                self.count += 1;
                if self.count > ENTRIES {
                    return Err(Error::Limit("entries").at(path, number));
                }
                if !local.insert(id) || (!correction && self.entries.contains_key(id)) {
                    return Err(Error::Duplicate(id.to_owned()).at(path, number));
                }
                self.entries.insert(
                    id.to_owned(),
                    Definition {
                        file: self.paths.len(),
                        line: number,
                    },
                );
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
