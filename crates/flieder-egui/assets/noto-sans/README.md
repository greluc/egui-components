# Noto Sans

The optional `noto-sans` feature embeds the unmodified Regular and SemiBold
TrueType faces from [Noto Sans 2.015](https://github.com/notofonts/latin-greek-cyrillic/releases/tag/NotoSans-v2.015).
These are the files used by [Spurwerk's theme implementation](https://github.com/Spurwerk-HQ/Spurwerk/tree/76d7ee0c846f3b031c46842e170895b43bdc1b98017865153421b5810939a0fa/crates/theme/fonts).
The owner of the font software is credited in [OFL.txt](OFL.txt).
Distribute the copyright and licence with the faces.

| File | SHA-256 |
| --- | --- |
| NotoSans-Regular.ttf | `478c558ea716033cd60c03438f628dfa75694dcf6b5f6d505a2f05fd2b4f3823` |
| NotoSans-SemiBold.ttf | `a4e91fd530ac2b4ef5367240144ff37d7d65d66cf76f2e9a2187b93c676f92d0` |
| OFL.txt | `cee9892f9f0cc8fe882c9e9537ee6a89621d86ee7ceaf70b02e2b2b1c25c061a` |

Use `typography::install` on the host's font definitions, then pass them
to egui. Call `typography::apply` to opt into shared sizes and weights.
Retain existing script fallbacks and fixed-width families. A host that
already includes these files should use its existing registration.
