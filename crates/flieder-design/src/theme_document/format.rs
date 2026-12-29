use super::{Error, Table, ThemeDocument, Value};
use crate::ThemeFile;

const MAX_EXTENSIONS: usize = 32;
const MAX_DEPTH: usize = 16;
const MAX_NODES: usize = 16_384;
const MAX_KEY: usize = 128;

pub(super) fn read(bytes: &[u8]) -> Result<Table, Error> {
    if bytes.len() > ThemeDocument::MAX_BYTES {
        return Err(Error::at("$", "theme exceeds 512 KiB"));
    }
    let text =
        str::from_utf8(bytes).map_err(|e| Error::at(format!("byte {}", e.valid_up_to()), e))?;
    let mut root = ThemeFile::decode(text)?;
    if root.get("schema").and_then(Value::as_integer) == Some(1) {
        if root.contains_key("extensions") {
            return Err(Error::at("extensions", "extensions require schema 2"));
        }
        root.insert("schema".into(), ThemeDocument::SCHEMA.into());
    }
    Ok(root)
}

pub(super) fn encode(root: &Table) -> Result<String, Error> {
    let source = toml::to_string(root).map_err(|e| Error::at("$", e))?;
    if &read(source.as_bytes())? != root {
        return Err(Error::at(
            "$",
            "the theme cannot be written without changing its values",
        ));
    }
    Ok(source)
}

pub(super) fn check_limits(root: &Table) -> Result<(), Error> {
    if root
        .get("extensions")
        .and_then(Value::as_table)
        .is_some_and(|t| t.len() > MAX_EXTENSIONS)
    {
        return Err(Error::at("extensions", "more than 32 extensions"));
    }
    let mut remaining = MAX_NODES - 1;
    check_table(root, 1, &mut remaining, &mut String::from("$"))
}

fn check_table(
    table: &Table,
    depth: usize,
    remaining: &mut usize,
    path: &mut String,
) -> Result<(), Error> {
    reserve(remaining, table.len(), path)?;
    for (key, value) in table {
        if key.is_empty() || key.len() > MAX_KEY {
            return Err(Error::at(
                path.as_str(),
                "expected keys of 1 to 128 UTF-8 bytes",
            ));
        }
        let length = path.len();
        path.push('.');
        path.push_str(key);
        check_value(value, depth + 1, remaining, path)?;
        path.truncate(length);
    }
    Ok(())
}

fn reserve(remaining: &mut usize, count: usize, path: &str) -> Result<(), Error> {
    *remaining = remaining
        .checked_sub(count)
        .ok_or_else(|| Error::at(path, "more than 16384 nodes"))?;
    Ok(())
}

fn check_value(
    value: &Value,
    depth: usize,
    remaining: &mut usize,
    path: &mut String,
) -> Result<(), Error> {
    if depth > MAX_DEPTH {
        return Err(Error::at(path.as_str(), "more than 16 levels"));
    }
    match value {
        Value::Table(table) => check_table(table, depth, remaining, path),
        Value::Array(values) => {
            use std::fmt::Write;

            reserve(remaining, values.len(), path)?;
            for (index, item) in values.iter().enumerate() {
                let length = path.len();
                write!(path, "[{index}]").map_err(|e| Error::at(path.as_str(), e))?;
                check_value(item, depth + 1, remaining, path)?;
                path.truncate(length);
            }
            Ok(())
        }
        Value::Float(number) if !number.is_finite() => {
            Err(Error::at(path.as_str(), "expected a finite number"))
        }
        Value::Datetime(_) => Err(Error::at(
            path.as_str(),
            "use quoted text for dates and times to preserve their precision",
        )),
        Value::String(_) | Value::Integer(_) | Value::Float(_) | Value::Boolean(_) => Ok(()),
    }
}
