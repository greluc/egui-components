# Input changes across windows

The host supplies the saved preference and a **report of simultaneous input
capabilities**. Pointer movement alone tells us nothing about the presence of
a touch screen. Keep the saved choice separate from the layout of each window.

## Resolve the size

Use the [shared policy](density.md) on every window. Pass the current
device report to the resolver. A branch that treats everything other than
Precise as Touch enlarges the entire application on unknown hardware.

```rust
use flieder_egui::design::{Capabilities, DensityPreference};
use flieder_egui::Density;

fn effective(saved: DensityPreference, input: Capabilities) -> Density {
    saved.resolve(input, Density::Comfortable)
}
```

| Simultaneous input | Choice | Commands, toggles, search | Toolbar, segments, table rows | Gap |
| --- | --- | ---: | ---: | ---: |
| Unknown or precise only | Automatic, Comfortable or saved Touch | 36 | 36 | 8 |
| Unknown, precise only or hybrid | Compact | 32 | 28 | 6 |
| Hybrid | Comfortable | 36 | 36 | 8 |
| Hybrid | Automatic or Touch | 48 | 48 | 12 |
| Touch only | Any | 48 | 48 | 12 |

These are minimum hit heights and gaps between independent controls, in
logical points. Connected segments share a boundary. A large font can increase
the allocation. Apply `appearance::layout(ui.style_mut(), size, Motion::Reduced)`
before measuring controls in a host palette. Use `appearance::complete` to apply
a common palette as well. Keep the supplied font families and text enlargement.

## Handle the first contact

1. Keep the last displayed geometry for each viewport. Route a press to the
   window and target the person actually saw. A paired touch and primary
   pointer event counts once with `first_presses(ui, &response)`. Do not also
   dispatch the release click for that command.
2. Collect device reports in observation order. A direct touch is positive
   evidence even if it arrives before the first platform report. Finish the
   gesture at the displayed size. Apply the new capabilities on the next
   layout and request a fresh report. Distinguish a real touch event from
   its compatibility mouse event.
3. Repaint the affected views. A delayed mouse-only report must not
   invalidate a newer contact. With a current removal or an unknown report
   and no remaining touch evidence, return to the desktop size. Restore a
   saved Touch preference only after confirmation.

Detection, report ordering, capability confirmation, persistence and dispatch
remain in the host. A device report cannot be dated by Flieder. Use a generation
or equivalent ordering mechanism in the host. The example uses ordinary
commands and leaves independent safety inputs alone.

## Verification

Run the [public viewport test](../../crates/flieder-egui/tests/input_switching.rs)
with `cargo test --locked -p flieder-egui --test input_switching`. It injects
touch and pointer events on the second compact command. After reflow the first
command covers that contact point. The second command receives exactly one press,
the release fires neither command and the root viewport gets no event.

### Historical 0.3.0 checks

These archived checks document the earlier host policy, including its
larger fallback for unknown devices. They do not establish conformance
with [the current desktop default](../adr/0013-touch.md).

The isolated Windows consumers used Rust 1.101.0, egui 0.38.1 and either
`flieder-egui = "=0.3.0"` from the offline crates.io cache or the Flieder
source tree. No optional Flieder feature is required. The inputs below are
synthetic. No physical device, native compositor, screen reader or running
Spurwerk installation took part.

The relevant layout, action, field and density sources were unchanged between
the [0.3.0 tag](https://github.com/greluc/flieder/tree/v0.3.0) at
`08ae457e77008c198e816a45b30e89f4d4bae7fd1218c5cfc8b25fc0479317dc`,
the main checkout at
`1157275138f38531e037c117ae96b3c819cf2014d9476ef48c138c1267fc909b`
and the integration tree at
`9ff33e8bf0d176e729ec8925e2e744352d1640d245607db6d4b664108cd324f3`.
The cached archives matched the SHA-256 checksums in the registry lockfiles.

| Crate | Version | Archive |
| --- | --- | --- |
| `flieder-design` | 0.3.0 | `9c29c655102d5be325d826ab4a465e08326c15fbbbde29214da23cee25583ae2` |
| `flieder-egui` | 0.3.0 | `6ea11549cd7d97d61b5f099ebac6403b4d26d8443070398fb47fec5865738788` |

| Spurwerk source | Palette coverage |
| --- | --- |
| #396 `76d7ee0c846f3b031c46842e170895b43bdc1b98017865153421b5810939a0fa` | The four common modes with a personal teal accent and the original Dimmed profile |
| #397 `50d6513c76b810be10acc760e3c6177b87bb27101601274e192bceab96ffe056` | The four common modes on the original dark kit. This revision ships no Dimmed profile. |

Both snapshots define 28-point buttons, 8-point spacing and a separate 40-point
touch token in `crates/theme/themes/dark/layout.toml`. Those stock settings alone
do not deliver the requested touch sizes. The isolated consumers applied the
then-current host policy to Flieder controls using each kit's actual fonts and
catalogues. The product sources, lockfiles and device handling stayed untouched.

Both original UI kits passed all eight button tests with
`cargo +1.101.0 test --offline --locked -p spwk-ui-kit --lib button::tests`.

With both the registry and local builds, #396 passed 80 sequences and #397
passed 64, giving 288 in total. Each host loaded the kit's bundled German and
British English translations, used reduced motion and ran all four saved choices
at 100% and 300% text size. The #396 kit supplied the text scale. The #397
test host scaled its text styles after kit installation. Each build resolved
one egui version and used the host fonts without Flieder's bundled font feature.

Each sequence checked actual command, toggle, toolbar and search targets,
button names in AccessKit and the layout minima for table rows and segments.
It repeated the detached press with a simultaneous precise-only report and
with a hybrid report. A delayed mouse report, mouse motion and an out-of-order
older report left the touch layout intact. A confirmed connection and removal
within one frame interval restored the saved desktop choice. The simulated
host supplied ordered reports and the protection against stale ones.
