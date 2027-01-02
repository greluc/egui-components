//! Resource limits for named Fluent inputs.

mod expansion;
mod limits;
mod reference;
mod tracking;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::Error;

pub use limits::{
    DEPTH, ENTRIES, ENTRY_BYTES, EXPANDED_BYTES, EXTENSION_BYTES, EXTENSIONS, FALLBACKS,
    FILE_BYTES, FILES, NAME_BYTES, TEXT_BYTES,
};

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
pub(crate) struct Expansion {
    entries: HashMap<String, expansion::Definition>,
    labels: HashMap<&'static str, usize>,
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

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(super) struct Span {
    file: usize,
    line: usize,
    bytes: usize,
}
