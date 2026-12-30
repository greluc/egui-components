# Flieder presentations

[Open Reviewing a draft](index.html) for a working 16∶9 presentation. It follows
a person trying to preview a document with a missing title in the
[Flieder gallery](../web/index.html). Try the same task by keyboard or touch.
The comparison uses the actual English and German error messages. The image
shows the focused input in each mode. The table uses the
[target and gap tokens](../tokens/flieder.tokens.json).

| Appearance | PowerPoint template | PowerPoint example | Impress template | Impress example |
| --- | --- | --- | --- | --- |
| Dark | [POTX](flieder-dark.potx) | [PPTX](flieder-dark.pptx) | [OTP](flieder-dark.otp) | [ODP](flieder-dark.odp) |
| Light | [POTX](flieder-light.potx) | [PPTX](flieder-light.pptx) | [OTP](flieder-light.otp) | [ODP](flieder-light.odp) |
| Dark high contrast | [POTX](flieder-dark-contrast.potx) | [PPTX](flieder-dark-contrast.pptx) | [OTP](flieder-dark-contrast.otp) | [ODP](flieder-dark-contrast.odp) |
| Light high contrast | [POTX](flieder-light-contrast.potx) | [PPTX](flieder-light-contrast.pptx) | [OTP](flieder-light-contrast.otp) | [ODP](flieder-light-contrast.odp) |

## Start a presentation

Make [Noto Sans Regular and SemiBold](../crates/flieder-egui/assets/noto-sans/)
available to the desktop editor. The code example uses Consolas. Choose a
local monospace replacement and check the line breaks if it is unavailable.
Desktop files use installed fonts. Each includes its own editable contents
and one embedded screenshot. Start with Dark and choose a different edition
when needed. The opening and closing titles use lime on violet.
The navigation controls use the shared [component stylesheet](../web/flieder.css).
Table headings use neutral control surfaces, with distinct dividers below
each row. PowerPoint exposes deep violet and lime as separate editable
theme colours in the second and third accent slots. These slots stay fixed
when the main action changes between lime in dark mode and violet in light
mode. Body text, links and the slide background use the design D palette.
High contrast covers use the canvas and text pair.

- In PowerPoint, create a presentation from the POTX and select a Flieder
  layout under **New Slide**. Use **View → Slide Master** to edit the
  shared layouts and placeholders. Edit the existing data slide to keep
  the formatted table. [Microsoft’s template workflow](https://support.microsoft.com/en-us/powerpoint/create-and-save-a-powerpoint-template)
  explains how to save a customised copy.
- In Impress, open the OTP to create a presentation. Duplicate the sample
  slide for the exact text, image and table positions. Use **View → Master
  Slide** to edit the Cover or Content master. The eight ODF layout
  descriptions need not appear as custom entries in the layout picker.
  See [the Impress guide to masters and templates](https://books.libreoffice.org/en/IG262/IG26202-SlideMastersSlideTemplates.html).
- In a browser, open [index.html](index.html) directly in the checkout.
  Choose **Appearance**, then use **Previous**, **Next**, Left or Right.
  **Show all** displays the full sequence. Copy the address with a slide
  fragment to open that slide. Without scripting, all slides remain readable.
  **System** follows the screen colour scheme and increased contrast,
  falling back to Dark when the colour scheme is unavailable. Print and
  browser PDF output use Dark, or Dark high contrast for increased contrast.
  A fixed appearance applies to both screen and print. Forced colours take
  precedence. Enable background graphics and CSS page size for one wide
  slide per page. Without scripts the illustration uses its dark version.

The [single-file HTML deck](standalone.html) embeds the navigation,
four captures, Noto Sans, its licence, the styles and the Rust input
module. Re-export it after changing the [browser bundle](../web/input.js).
Use a new destination path from the repository root.

```text
python -B web/offline.py presentations/index.html path/to/review.html
```

## Plan the story

| Layout | Use |
| --- | --- |
| Title | Name the task in one line. Add greluc and a short subtitle. |
| Chapter | Mark a change in subject with a section number and topic. |
| Text | Ask one question, give the answer and explain its consequence. |
| Compare | Use parallel labels and short examples. Mark changes of language. |
| Image | Show the relevant detail. Explain the observation in real text and update the alternative text. |
| Data | Keep a simple header row. Give units and the source of the values. |
| Code | Show one complete example as editable text. Explain what changes for the user. |
| Closing | End with a question or task the audience can act on. |

Use 42 pt for the title, 32 pt for headings and 24 pt for body text. Keep
supporting text at or above 18 pt. Split a crowded slide. Keep each slide
title unique and read the contents in order, including any table. Check
the focus example at the actual projection distance. Describe the image
aloud and make the accessible HTML available before the session. These
checks follow [Microsoft’s accessibility guidance](https://support.microsoft.com/en-gb/accessibility/powerpoint/make-your-powerpoint-presentations-accessible-to-people-with-disabilities)
and [WAI’s guidance for presenters](https://www.w3.org/WAI/teach-advocate/accessible-presentations/).
The example uses the shared `--action` minimum from
[Flieder’s button styles](../web/flieder.css). The presentation calls
[`fliederInput`](../web/README.md#resolve-control-size) on its navigation bar.
The embedded Rust module confirms touch support or a touch interaction
before increasing the default from 36 to 48 CSS pixels. Navigation stays
usable at desktop size if WebAssembly is unavailable or blocked.
[Personal density](../docs/design/density.md)
lets people choose smaller controls on hybrid devices. A saved Touch
choice takes effect only while touch is available.

For a new language, localise headings, controls, status messages, image
descriptions and screenshots together. Set proofing languages. Provide
faces with the required glyphs, mirror the reading edge and check mixed
directions in the target application. A stress test with long text and
different scripts cannot establish readiness for that language.

## Maintain the sources

The editable [HTML](index.html) is also the content source for both
[PresentationML](https://learn.microsoft.com/en-us/office/open-xml/presentation/structure-of-a-presentationml-document)
and [OpenDocument](https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part3-schema/OpenDocument-v1.3-os-part3-schema.html)
packages. Keep the markup well formed for the XML parser and retain the
eight section IDs. Each direct child has a `data-box` with horizontal offset,
vertical offset, width and height in points on a 960 × 540 pt page.
The first item is the title, followed by content in reading order. Edit
the source and [responsive CSS](slides.css) before regenerating. Rebuilding
replaces all native files. Keep presentation-specific edits in a copy.

After a gallery change, run `node presentations/capture.cjs` to replace
the four `review-*.png` files before rebuilding. This opens the gallery
at 512 CSS pixels wide and twice the device pixel density. It clears the
title and activates **Preview draft** by keyboard. Verify that each image
includes the heading, error and focused field. Update the alternative
text if the message changes.

The native build and structural tests use the Python 3.11+ standard library.
The optional browser checks use the gallery's Playwright browsers and
axe-core. Run from the repository root.

```text
python -B presentations/build.py
python -B presentations/build.py --check
python -B -m presentations.test_templates
node presentations/test_slides.cjs
```

Before distributing a deck, check opening, inserting and replacing content,
reading order, text fit and printing in the actual target application.
Schema validation, Impress import and browser checks cannot confirm
PowerPoint rendering or assistive technology behaviour.
