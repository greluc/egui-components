# Flieder across products and media

> [0006](0006-personal-themes.md) supersedes the restriction on personal
> colour and theme selection in egui applications. The brand defaults stand.
> [0007](0007-control-size.md) limits the hybrid minimum to automatic sizing.
> [0009](0009-lime.md) replaces the greluc colour defaults.
> [0010](0010-identities.md) separates greluc authorship and LucWerk projects.

Accepted by the owner for local implementation. greluc is the umbrella
brand, Flieder the design system and Flieder UI its Rust libraries.
The identity conveys care, clarity and accessibility. An unchanged original
logo or the lowercase greluc sender identifies the source.

## Decision and scope

The owner selected one violet scale for every project and medium. Use
#3C1F66 for large fields and #58279C for primary commands. Keep meaningful
domain signals, accessibility overrides and supplied marks. The product
and team colour choices in [0002](0002-shared-design.md) and
[0003](0003-themes-and-fluent.md) are superseded for greluc. Existing free
colour APIs remain available for migration and external applications.
Preserve existing catalogue and settings formats during comparison.
Do not present a colour chooser in a greluc application.

[0004](0004-distribution-and-type.md) still governs registry packages.
Extend Noto Sans and the four appearances to web and publishing. Follow
the [design contract](../design/README.md) for logical targets, including
the 48-unit touch and hybrid minimum. Keep the 0.38.1 egui pin. Separate
native runtime dependencies in an unpublished workspace member. Ship the
versioned design values and CSS as ready files. Generate editable Office,
OpenDocument and technical masters locally. Keep published brand resources
separate from product assets and commands.

Use System as the initial preference on interactive surfaces. Resolve an
absent colour scheme to Dark. Preserve forced colours and personal settings.
Use Dark for the default fixed edition, including PDF. Retain the lighter
print alternatives and the engineering geometry at actual size.

## Consequences and rollback

Recheck layout where touch controls grow. Budget for an extra shared label
and verify all host catalogues. Keep the dependency-free core usable on
Rust 1.99.0. No product cutover, remote write, release or change of minimum
compiler follows from this decision. Adoption requires a tested host pin,
platform evidence and the applicable release approvals.

For a rollback restore the last tested host manifests, lockfile, resources,
tokens and CSS as one set. Retain the saved source profile and preference
until migration is accepted. Keep issued documents with their original
revision and template version. Reissue corrections with a new revision.
