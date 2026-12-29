# Rotated outlines in a host palette

Enable the `icons` feature on `flieder-egui`. Use `Icon::paint` for standard
sizes and quarter turns in the current text colour. For a freely sized or
rotated outline, `Icon::rasterize` supplies a monochrome mask. The host chooses
the tint on each draw.

For a positive logical side length, scale the 24-point artwork to the target
physical resolution. Keep the texture handle in the rendering context. Refresh
the mask when the icon or rounded physical resolution changes. Propagate a
rasterisation error or draw the host's fallback.

```rust
let pixels = side * ui.ctx().pixels_per_point();
let mask = Icon::Expand.rasterize(IconSize::Large, pixels / 24.0)?;
let texture = ui.ctx().load_texture("expand", mask, TextureOptions::LINEAR);
```

Resolve the semantic colour from the current view before painting. To keep an
individual colour across theme changes, pass that colour directly as `ink`.
The same texture can serve both roles in a single frame.

```rust
let ink = appearance::colour(theme.palette.accent);
let bounds = Rect::from_center_size(centre, Vec2::splat(side));
let uv = Rect::from_min_size(Pos2::ZERO, Vec2::splat(1.0));
let mut mesh = Mesh::with_texture(texture.id());
mesh.add_rect_with_uv(bounds, uv, ink);
mesh.rotate(Rot2::from_angle(angle_radians), centre);
ui.painter().add(mesh);
```

The mesh keeps the requested fractional size in logical points. In egui 0.38.1,
`Image::paint_at` rounds the destination rectangle to physical pixels.
Allow space for the corners when rotating. Keep the interactive target and
its accessible name independent of the artwork. Product and safety symbols
remain with the host.

## Checks

Run `cargo test --locked -p flieder-egui --features icons --test icons --test rotated_icons`.
The [public test](../../crates/flieder-egui/tests/rotated_icons.rs) checks a
31.5-point outline at 125% scale. It verifies the 39-pixel mask, a 60-degree
rotation and both tints on the first frame of each of the four modes.

An isolated egui host also exercised unmodified copies of Spurwerk's
`crates/ui-kit/src/svg_outline.rs` with their respective mark definitions.
The SHA-256 prefixes of the two source files were `52dee88035a4ec53` (m0c)
and `bbb50987ce6a9cf7` (m1b). Check, Expand, More, Search and Close all kept
their size, rotation and texture across mode changes at 100%, 125%, 150% and
200% scale. Each draw used the current accent or the fixed host colour.
Both adapters left their local marks to the host. This check covered the
renderers in isolation and did not run the desktop application.
