# 0003 — Resolve themes and Fluent catalogues in the shared library

The owner selected a shared runtime for all four desktop projects. This extends
[0002](0002-shared-design.md) and supersedes the division of theme and language
work in [0001](0001-library.md). Adoption is staged per application.

## Decision

Use `flieder-design` for named themes, custom seeds, surface overrides, modes
and contrast checks. Use `flieder-i18n` for Fluent resources, lookup, plural rules,
attributes, typed shared labels and missing-message fallback. The adapter exposes
this runtime through `fluent`. Projects that only need colour data avoid a
renderer or localisation dependency. The desktop target includes both.

P4KX and Tallyline already use fluent-bundle 0.16.0 and unic-langid 0.9.6.
The concurrent formatter uses intl-memoizer 0.5.3 from the same dependency tree.
A project can pass its formatter, choose isolation and validate its own resource
contract. The library does no file discovery or network loading. Keep access
control, safety meanings, legal texts and distribution with each product.

## Compatibility

Use the [integration guide](../hosting.md) and compare current application
outputs before switching. Test the original resource sets and distinguish
visual fidelity from matching an accent. Reject an invalid candidate before
replacing the active catalogue or theme. Keep signed revisions and registry
requirements intact. Roll back the host adapter and its dependency pin together.
Publication remains separate.
