# Evidence behind Flieder

Reviewed for the 0.38.1 implementation and the first portable token contract.
Recheck the linked sources at release, when platform behaviour changes or
before updating a dependency. The [brand chapter sources](../../brand/handbook.md)
cover identity, editorial, visual, print and media practice. The following
decisions govern implementations.

## Standards and stronger product targets

Use [WCAG 2.2](https://www.w3.org/TR/WCAG22/) at A and AA for the whole web
process, including authentication, errors, third-party steps and alternate
states. Apply the [WCAG2ICT guidance](https://www.w3.org/TR/wcag2ict-22/)
to non-web software and documents and check the applicable clauses of
[ETSI EN 301 549 V4.1.1](https://www.etsi.org/deliver/etsi_en/301500_301599/301549/04.01.01_60/en_301549v040101p.pdf)
including general requirements, web (9), non-web documents (10), software
(11) and support (12). Record the edition required by the actual procurement
or jurisdiction separately. This technical baseline makes no legal or
whole-product conformance claim.

| Evidence | Flieder application |
| --- | --- |
| [Text contrast](https://www.w3.org/TR/WCAG22/#contrast-minimum), [enhanced contrast](https://www.w3.org/TR/WCAG22/#contrast-enhanced), [non-text contrast](https://www.w3.org/TR/WCAG22/#non-text-contrast) | Apply 4.5∶1 to all normal-mode reading text and 7∶1 in high contrast, including headings. Require 3∶1 for essential graphics, controls and focus. Verify text over each surface after compositing. |
| [Minimum target](https://www.w3.org/TR/WCAG22/#target-size-minimum), [enhanced target](https://www.w3.org/TR/WCAG22/#target-size-enhanced), [Android](https://developer.android.com/design/ui/mobile/guides/foundations/accessibility), [Windows](https://learn.microsoft.com/en-us/windows/apps/develop/input/touch-interactions), [Apple](https://developer.apple.com/videos/play/wwdc2024/10085/?time=845) | WCAG specifies 24 CSS px at AA and 44 at AAA with exceptions. Automatic uses 48 logical units on confirmed touch and hybrid systems. Unknown input uses the [desktop default](density.md) of 36 or a compact preset of 28. Check actual physical usability separately. |
| [Focus appearance](https://www.w3.org/TR/WCAG22/#focus-appearance), [focus visibility](https://www.w3.org/TR/WCAG22/#focus-not-obscured-minimum), [keyboard practice](https://www.w3.org/WAI/ARIA/apg/practices/keyboard-interface/) | Adopt a two-unit perimeter, separate selection and keep the whole indicator visible, including under sticky bars. Compare focused and unfocused pixels. |
| [Dragging](https://www.w3.org/TR/WCAG22/#dragging-movements), [pointer cancellation](https://www.w3.org/TR/WCAG22/#pointer-cancellation), [motion](https://www.w3.org/TR/WCAG22/#animation-from-interactions) | Provide single-pointer and keyboard routes, permit cancellation, honour reduced motion, retain static progress. |
| [Reflow](https://www.w3.org/TR/WCAG22/#reflow), [text resize](https://www.w3.org/TR/WCAG22/#resize-text), [spacing](https://www.w3.org/TR/WCAG22/#text-spacing) | Test 320 CSS px, corresponding to 1280 at 400% zoom. For vertically written content check the 256 CSS px height case. Separately test text at 200%, line height 1.5, paragraph space 2em, letter space 0.12em and word space 0.16em. |
| [Modal pattern](https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/), [multi-thumb pattern](https://www.w3.org/WAI/ARIA/apg/patterns/slider-multithumb/), [GOV.UK error summary](https://design-system.service.gov.uk/components/error-summary/) | Keep focus inside a modal and restore the invoker. Give each range endpoint a stable name and tab order. Connect errors to individual controls and keep the user's data. |
| [Notification guidance](https://www.w3.org/WAI/tutorials/forms/notifications/), [accessible names and descriptions](https://www.w3.org/TR/accname-1.2/#comp_hidden_not_referenced) | Announce new failures once. Remove references to inactive errors because a referenced hidden description may still be read. |

## Adaptation and language

[Window size classes](https://developer.android.com/develop/ui/compose/layouts/adaptive/use-window-size-classes)
and [canonical layouts](https://developer.android.com/develop/ui/compose/layouts/adaptive/canonical-layouts)
inform the four thresholds. The conversion to logical units and the three-pane
limit are Flieder decisions. Apply [Fluent's spacing practice](https://fluent2.microsoft.design/layout)
and [USWDS typography guidance](https://designsystem.digital.gov/components/typography/)
with the actual content and audience. Respect [media features](https://www.w3.org/TR/mediaqueries-5/),
[forced colours](https://www.w3.org/TR/css-color-adjust-1/#forced) and
[logical properties](https://www.w3.org/TR/css-logical-1/). Test hybrid
pointing, keyboard-only use, short viewports and reduced motion separately.

Use W3C guidance for [language tags](https://www.w3.org/International/articles/language-tags/),
[base direction](https://www.w3.org/International/questions/qa-html-dir) and
[inline isolation](https://www.w3.org/International/articles/inline-bidi-markup/).
For editor behaviour use Unicode [bidi](https://www.unicode.org/reports/tr9/),
[segmentation](https://www.unicode.org/reports/tr29/) and
[line breaking](https://www.unicode.org/reports/tr14/). Test [Fluent selectors](https://projectfluent.org/fluent/guide/selectors.html)
with the language's plural categories. Use [pseudolocales](https://developer.android.com/guide/topics/resources/pseudolocales)
for early stress testing followed by review from proficient readers.

## Formats and implementation evidence

The [DTCG format](https://www.designtokens.org/tr/2025.10/format/) and
[colour module](https://www.designtokens.org/tr/2025.10/color/) are Community
Group specifications. Flieder uses resolved sRGB values and explicit mode
groups so that consumers can read the file without a [resolver](https://www.designtokens.org/tr/2025.10/resolver/).
The [icon register](../../icons/README.md) fixes the Tabler source and licence.
The [egui inventory](egui.md) links to the exact widget and rendering sources.
The [native integration matrix](integrations.md) links each independently
versioned crate to its source and runtime. See [the publishing instructions](../../documents/README.md),
[slide formats](../../presentations/README.md) and [drawing register](../../drawings/README.md)
for format-specific sources and limitations.
