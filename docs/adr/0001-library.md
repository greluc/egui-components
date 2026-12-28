# 0001 — Share the egui widget layer

Accepted on 28 December 2026.

Applications need consistent keyboard, layout and accessibility behaviour.
A shared application shell would couple their graphics backends, domain state,
asset pipelines and release schedules. Per-project copies would require
duplicating accessibility corrections.

Keep a renderer-independent crate on egui 0.38.1 with default features disabled.
The test-only egui_kittest 0.38.1 dependency and egui default fonts run headless
checks. Both dependencies come from crates.io. Cargo.lock pins transitive inputs.
The host owns eframe, wgpu, windowing, fonts, palettes, internationalisation and commands.
A consumer on a different egui minor must align versions and rerun its own checks
before exchanging widget types.

Review every added dependency, renderer assumption and version change with a
consumer. Expand the public API when a concrete use case demonstrates the need.
Preserve existing consumers on the previous revision until their tests pass.
