# 0008 · Portable themes and independent language extensions

**Status** Proposed for review. Implemented locally after 0.3.0. No automatic migration or distribution change.

## Context

[Personal themes](0006-personal-themes.md) resolve four modes. The published
schema 1 reader rejects new keys. A resolved palette alone cannot represent
inheritance, localised pack metadata or another application's drawing roles.
A shared Fluent namespace also lets two independently maintained files collide.

## Decision

Use a [schema 2 TOML document](../portable-themes.md) with the same four
common modes and stable ID. A versioned envelope per qualified application
name separates product data from common colours. Writers retain the entire
value tree, validate all registered projections, and refuse a representation
that changes values or exceeds the budget. A reader without a required
validator must decline the document. An unknown optional payload can be
carried unchanged. Existing schema 1 inputs remain readable.

Use the same qualified names and positive version numbers for
[Fluent extensions](../fluent-extensions.md). Each extension has its own
language chain and function policy. FTL remains a sequence of named
source bytes, independent of the palette and its file budget.

## Compatibility and adoption

The 0.3.0 reader cannot read schema 2. Flieder never initiates an export.
A host can create a separate copy on first launch without overwriting an
installed profile.
Keep the original file and selected IDs until the application has validated
a separate candidate and completed its own save. Opening and saving a new
document may normalise TOML layout and comments. Applications requiring
byte preservation must retain the original bytes.

The owner of each application defines its reserved IDs, supported versions,
inheritance, protected roles, warning handling, translations and storage.
No product-specific migration, selection change or deployment is authorised
by this decision. Before a future incompatible schema change, record a
successor and resolve product policy questions with the owner. Roll back by
restoring the preserved sources and previous application pin.
