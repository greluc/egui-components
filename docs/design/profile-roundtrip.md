# One portable document per profile ID

## Direct schema 2 consumer check

Spurwerk uses one new `profile.theme.toml` per ID. The optional
`org.spurwerk.spurwerk` extension has version 1. This Windows check used
the [crates.io release](https://crates.io/crates/flieder-design/0.4.0)
with `theme-file` and the new synthetic `dusk-study` document.

Two external tests passed against an isolated M1b working copy based on
`2f51429c` with local reader changes. The default inherited from `dimmed`
in dark mode. Each of the four explicit palette choices followed the
shared canvas and link colours. After a foreign editor changed the name
and accent, both optional payloads survived. Spurwerk still reported one
Stop colour substitution and 17 contrast findings. All measured ratios
remained bit-identical, including 4.49900026652150853 against 4.5.
Installation rejected five reserved IDs and one case collision.
The reader accepted 524,288 bytes and rejected 524,289. The original
source stayed unchanged.

In this development snapshot 64 of 65 original M1b tests passed.
`refuses_values_of_the_wrong_form` expected a value error for `nan`.
Flieder rejected it at `tokens.space.1` and the host mapped the diagnostic
to a syntax error. The M0c snapshot based on `002fcf7b` had no direct
reader yet. These checks cover the resolver. Display of simultaneous
warnings, saved per-setting choices and filesystem naming remain host
integration checks.

### Independent reader

The published `flieder-egui` adapter exposed the same document API with
`theme-file`. Three external tests used `ThemeDocument::parse` without
registering the product namespace. After each save, the optional table,
version, base, mode and original colours were intact. The link
`#6B88A9` on `#1D1F22` and the separate ratio 4.499 both failed the
unrounded comparison despite displaying as 4.50. The personal colours
`#404040` and `#FFFFFF00` remained unchanged.

An oversized edit and an unknown required namespace left the last valid
document intact. A non-finite value produced a field path ending in
`tokens.space.1`. Four [structure tests](../../crates/flieder-design/tests/theme_limits.rs)
from the published design archive covered envelope validation, key
and namespace limits, depth and node counts, and expansion beyond
the byte limit on serialisation.

## Earlier test model

The remaining measurements describe a separate experimental projection.
Spurwerk's direct format requires no conversion of earlier test packs.

[Flieder Design 0.4.0](https://crates.io/crates/flieder-design/0.4.0) is the
first stable release with the [schema 2 document API](../portable-themes.md).
Both Spurwerk migration branches passed an isolated read, edit and save
comparison. The five bundled profiles and one personal profile each kept
their own ID through all four common palettes.

### Inputs and checks

The comparison used Windows, Rust 1.101.0 and TOML 1.2.3. In each isolated
workspace the original `crates/theme` sources used
`flieder-design = { version = "=0.4.0", features = ["theme-file"] }`.
The first run used the extracted release archive. The repeat used the
crates.io dependency without a path or patch. Both archives had SHA-256
`e3c368a79bb66de963b57d8b4a9c75c5dfa39c052f4c2d4fb68008952bf3b0fc`.
Both runs produced the same measurements. The registry run used
`cargo test --locked --offline` for the original tests and four additional
temporary tests per branch.
The consumer passed `cargo fmt --check` and Clippy on all targets with
both default and all features.

| Spurwerk migration | Verified source revision | Original tests | Consumer tests |
| --- | --- | ---: | ---: |
| M1b, [#396](https://github.com/Spurwerk-HQ/Spurwerk/pull/396) | `2f51429ccf242f958724792d06aac85ccc919890a564e79f173de0f6d6d63371` | 60 | 4 |
| M0c, [#397](https://github.com/Spurwerk-HQ/Spurwerk/pull/397) | `271c6b79e370170d694b0b8ebd23cfd66d33a7d53012ef704b524cd4b6778ab7` | 49 | 4 |

The isolated source files matched both Git archives byte for byte
(56 files in M1b and 46 in M0c under `crates/theme`). Each migration
includes 13 TOML files across five bundled profiles. The
[earlier comparison](portable-acceptance.md#measured-limits) used a
Dark-only revision of #397.

### Round trip

The fixture uses the following model. Its extension names and fields
describe the test only.

1. Use the manifest ID as the common ID. Write all 13 `Palette::brand`
   colours for each of the four modes. Validate the resolved control
   colours against each palette. Compare the four standard Spurwerk
   themes with their own `brand_mode()` and `display_mode()` results.
2. Store one pack in optional `org.spurwerk.profile` version 1. Each
   filename keys a table of parsed TOML values. Keep manifest fields,
   token references and explicit overrides. Resolve bases with the
   corresponding branch's bundled themes. Compare a bundled source with
   its original and run `Pack::parse` and `install` for personal packs.
3. In optional `org.spurwerk.depot` version 1 store the gallery selection
   and 101 CSS property declarations grouped by scope. These came from
   `crates/gallery/src/theme.css` in
   [Depot #1](https://github.com/Spurwerk-HQ/Spurwerk-Depot/pull/1) at
   `289b4633fea0ff600ed42be9d52e413ab1e9e4b90a52fb735f5d032d62b63962`.
   The test supplies the gallery's TOML reader.
4. Register only the current application's validator. For each mode the
   gallery reads the whole `ThemeDocument`, changes its selection, sets
   the shared name and accent, and saves. Reopen with only the Spurwerk
   validator. Compare both tables, the ID, the common palette and the
   complete `InstalledTheme` with the expected values. Check the display
   reader independently and require a second serialisation to match.

The following sizes count UTF-8 bytes before the gallery edit. Each row
includes both extensions and all four palettes in a single document.

| Profile ID | M1b | M0c |
| --- | ---: | ---: |
| `dark` | 12,355 | 12,195 |
| `light` | 7,072 | 7,054 |
| `high-contrast-dark` | 7,137 | 7,119 |
| `high-contrast-light` | 7,138 | 7,120 |
| `dimmed` | 7,077 | 7,059 |
| `evening` | 5,649 | 5,649 |

The `dimmed` ID, its `dark` base and its `dark` mode are independent.
The resolver kept the German name *Gedimmt* and its distinct colours.
The personal `evening` pack inherited the Dimmed panel, distinct from
Dark. Its `accent.fill` remained `#472989` and its `text.link` reference
to `palette.mine` resolved to `#B9BCC1`. The two-step base chain and
personal values survived the shared accent change from `#126851` to
`#008478`.

### Whole-document limit

Both resolvers accepted `large-a` and `large-b` together as distinct
personal packs based on Dimmed. Each pack uses eight token files with
512 palette entries apiece. The 4,096 keys each consist of `c` and the
zero-padded 64-digit decimal index starting at zero. The RGB sequences
start at `#123400` and `#567800` respectively.

The one-ID model has different overhead from the earlier fixture.
To reproduce the [earlier byte counts](portable-acceptance.md#measured-limits)
exactly, a separate test added an ASCII `notes` string to the gallery
payload. The table shows both measurements for the new fixtures.

| Input | Unpadded bytes | Bytes with test notes | Result at both sizes |
| --- | ---: | ---: | --- |
| `large-a` | 325,429 | 346,588 | All four modes survived the gallery save |
| `large-b` | 325,429 | 346,586 | All four modes survived the gallery save |
| Both in one document | 645,756 | 667,282 | Input and edit rejected |

The negative case added the second pack under the gallery's `extra`
key. Both readers rejected oversized input. `set_extension` reported
the 512 KiB limit at `$`. The previous 346,588-byte document remained
byte-identical and still resolved to `large-a`. A separate Dimmed fixture
loaded and serialised at 524,288 bytes. At 524,289 bytes both input and
edit failed without changing the last accepted document.

The limit covers the entire schema 2 document. Both large documents
individually exceed Spurwerk's 256 KiB source-file limit. All individual
source token files fit that limit. Spurwerk retains the decision on its
file limit, packaging, folders and ZIPs. The check covers semantic
values in memory. It does not preserve TOML comments or layout and makes
no change to installed applications or their saved selections.
