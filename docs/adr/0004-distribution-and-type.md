# Distribute versioned desktop packages with one UI typeface

The owner selected a common UI typeface for desktop hosts and requested
a release for registry consumers. This supersedes the product font
exceptions and publication hold in [0002](0002-shared-design.md).

Use matching versions of the design core, Fluent runtime and egui adapter.
Publish through crates.io after the [release checks](../release.md).
The first release targets 0.1.0. Minimum Rust and egui versions remain
unchanged. Headless consumers need no renderer or font feature.

All desktop profiles use Noto Sans Regular and SemiBold. Enable
`noto-sans` in the adapter or register the same faces in the host.
Preserve data fonts, script fallbacks and the supplied licence. Hosts
retain layout, platform integration and independent acceptance checks.

Roll back a host by restoring its tested dependency pin, lockfile,
font resources and licence together.
