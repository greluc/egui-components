# greluc

Brand handbook

Personal work by greluc and projects by LucWerk

## Identity and language

### What greluc stands for

When work gets complicated, people should still know where they are, what will change and how to keep control.

#### Who this book is for

Start with identity and colour. Product teams can turn to Interaction. For a particular format, see Applications. Read greluc.pdf on screen and use greluc-light.pdf for printing. Both editions share the same page numbers.

#### Make the consequence visible

A reviewer can change one line in a report that goes to hundreds of readers. Put the exact revision, audience and changes in view together. Label the action ‘Send to reviewers’ when that is what happens. Keep ‘Save draft’ available as a separate step.

#### Show care in the details

Keep a draft when the connection drops. Return focus to the same field after a language change. Print an issue date on a handout so a reader can identify an outdated copy. Small decisions like these make the same promise across different media.

#### Decide what to remove

When the page feels crowded, protect the task, the evidence and the way back. Remove repeated branding and decorative detail first. Test the result by asking a new reader to describe what happens next.

### Names and attribution

Use greluc for the person behind the work and LucWerk for projects. Give each product its own name.

> The greluc g has a lime dot. LucWerk pairs a white L with a solid lime W.

#### Choose the right name

Sign a personal note or a photograph as greluc. Use LucWerk on a project page, a software release or a circuit board. The cover shows both uses. Keep Flieder as the name of the design system and Flieder UI for its libraries.

#### Keep the identity intact

Keep greluc in lower case and the capital L and W in LucWerk across languages. Use the complete logo when introducing a project. Use the 16 px symbol for a small screen icon. On a dark board, print the LW in white. Check that the gap between the letters stays open and the W stays connected.

#### Share the stage

Preserve product and partner artwork in its original colours. Agree permission and order before distribution. A host using Flieder keeps its own identity and theme.

### Sender and clear space

Use live Noto Sans SemiBold for names in email, forced colours and text-only layouts. Keep the sender searchable and resizable.

> Keep at least one em of clear space on all sides of greluc when it stands alone. The dotted perimeter shows the protected area.

#### Size the sender

One em equals the sender’s type size. At 20 CSS pixels reserve 20 CSS pixels on each side. Start at 20 pixels on screen and 16 points in print. Keep standalone text at least 16 pixels or 12 points. Inline attribution follows the body style.

#### Place it

Align the sender with the title or footer. Use the logo for the actual surface. Choose the violet artwork for light or lime backgrounds. On violet and dark grey, LucWerk keeps its white L and lime W. For greluc, the white g and lime dot on violet swap colours on dark grey. Keep the proportions and colours intact. Give an informative logo the name as its text alternative.

[Reference for artwork handling](https://www.gov.uk/government/publications/uk-space-agency-communications-resources/branding-guidelines)

### A direct, friendly voice

Use short, concrete sentences. Give readers the information they need to decide. Match the tone to the consequence.

#### Routine messages

Lead with the result. Name the item if more than one could be affected. Use sentence case. A button needs a precise verb and enough context to stand alone.

> Your draft is saved. You can continue on this device.
>
> <span lang="de-DE">Dein Entwurf ist gespeichert. Du kannst auf diesem Gerät weiterarbeiten.</span>

#### When a decision matters

> Delete this draft? You cannot recover it after deletion.
>
> <span lang="de-DE">Entwurf löschen? Du kannst ihn danach nicht wiederherstellen.</span>

#### When something goes wrong

Say what happened, what remains safe and how to recover. Avoid blame, jokes and unexplained codes. Only promise that a draft is safe if the product has verified it. Keep diagnostic detail available for support.

> The report could not be sent. Your draft is saved. Check your connection and try again.
>
> <span lang="de-DE">Der Bericht konnte nicht gesendet werden. Dein Entwurf ist gespeichert. Prüfe deine Verbindung und versuche es erneut.</span>

[GOV.UK guidance on errors](https://design-system.service.gov.uk/components/error-message/)

### Writing across languages

Write in British English and address German readers as du. Translate the whole task in context, including its accessible name and its result.

#### Give translators a complete thought

Provide the screen, purpose, audience and space available. Mark names and technical strings that must stay unchanged. Supply structured counts, amounts and dates. Let the language choose the plural form and word order. Compare the examples at zero, one and several items.

> You have reviewed all the changes.
>
> <span lang="de-DE">Du hast alle Änderungen geprüft.</span>

> One change still needs your review.
>
> <span lang="de-DE">Bitte prüfe noch eine Änderung.</span>

> 12 changes still need your review.
>
> <span lang="de-DE">Bitte prüfe noch 12 Änderungen.</span>

#### Keep dates unambiguous

Write ‘4 March 2027’ or ‘4. März 2027’ for the same example date. State the time zone for shared deadlines. Preserve a person’s chosen name and spelling. Test truncation with the longest real name and avoid forcing surnames into capitals.

[Fluent selectors](https://projectfluent.org/fluent/guide/selectors.html)
[Language tags](https://www.w3.org/International/articles/language-tags/)

## Visual system

### Violet and lime

Deep violet and lime identify greluc and LucWerk on covers and marks. In applications the main command changes colour with the surface. Keep red, amber and green available for status.

> White on deep violet (#3C1F66) gives 13.29:1. Deep violet on lime (#B2EC5E) gives 9.53:1. Both ratios are rounded.

#### Set the hierarchy

Give each task one main action. In dark mode use #152305 on lime #B2EC5E (11.81:1). In light mode use white #FFFFFF on violet #40216D (12.68:1). Use white on deep violet in high contrast. Keep secondary actions neutral and underline links.

#### Protect meaning

Keep lime separate from success and warning messages. Respect personal themes in egui. Keep status, safety and domain signals clear through labels and shapes. Preserve colours in evidence, photographs and supplied logos. Avoid decorative gradients and coloured shadows.

[WCAG luminance calculation](https://www.w3.org/TR/WCAG22/#dfn-relative-luminance)

### Four modes

Follow the system in apps and on the web. Default to dark with no signal or in static publications. Honour explicit choices. Forced system colours take priority.

> Links on each canvas. Light #6720B0 on #F4F6F7, dark #BD75FF on #10181E. High contrast light #6720B0 on #FFFFFF, dark #C383FF on #000000.

#### Test the rendered pair

Use the accent for links and focus. Leave a clear gap between the focus ring and the button edge. Check every surface after compositing, including selection, controls and pop-ups.

#### Set a clear floor

For greluc text, require at least 4.5:1 in standard modes and 7:1 in both high contrast modes. Require 3:1 for essential boundaries, informative graphics and focus. Compare unrounded ratios. Keep the action and current selection recognisable when the system removes custom colours.

[WCAG contrast](https://www.w3.org/TR/WCAG22/#contrast-minimum)
[Forced colours](https://www.w3.org/TR/css-color-adjust-1/#forced)

### Type and reading

Noto Sans Regular carries the text. SemiBold marks headings, important values and the sender. Keep the shapes of the letters intact.

> The heading identifies the task. The next line gives its scope. The final line identifies the version, without relying on colour.

#### Set type for the medium

Use 12 logical points for supporting text, 14 for controls and body copy, 20 for section headings, 30 for a detail title and 36 for a workspace title. On the web use 1rem for body text with a line height near 1.5. Aim for 66 characters per line in long Latin text. For print start at 12 pt with 18 pt leading. Increase type for the viewing distance.

#### Cover the writing system

Choose a matching face for missing scripts and a tested monospaced face for code and aligned data. Check combining marks, numerals and punctuation. Avoid simulated weights, all-capital paragraphs, full justification and fixed-height text boxes.

[USWDS typography](https://designsystem.digital.gov/components/typography/)
[Noto Sans](https://github.com/notofonts/latin-greek-cyrillic/releases/tag/NotoSans-v2.015)

### Alignment and space

Begin at the reading edge. Align the heading, first line of text and primary action. Give unrelated groups more space than items within a group.

> Build from four logical units. Start with 8 between related items, 16 inside a region and 32 between sections.

#### Keep the page calm

Use a four-unit grid for layout. Start with 16-unit outer margins in a narrow pane and 32 where space permits. Give notices 12 units of padding. Use a two-unit corner radius for controls, menus and windows. Keep large identity fields and page edges square.

#### Preserve relationships

Keep a value near its label and an error beside its field. Use space before adding a line. Where a boundary matters, test its contrast. Avoid enclosing every item in a box. Start alignment moves to the right in right-to-left layouts. Numeric columns can still align on the decimal separator.

[Fluent spacing guidance](https://fluent2.microsoft.design/layout)

### Icons with a purpose

Use Tabler Outline first. Match each icon to a stable meaning and show the action in words whenever an unfamiliar symbol would slow someone down.

> A moon means dark mode, a sun means light mode, a tick in a circle means success and a triangle marks a warning. Each example includes its meaning in text.

#### Treat the label as part of the design

Use the 24 by 24 grid, a two-unit stroke and round ends and joins. Scale evenly and inherit the text colour. Keep a generous hit area around the glyph. Give an icon-only control a localised name. Hide a decorative duplicate from assistive technology.

#### Fill a genuine gap

Search synonyms and inspect the current Tabler catalogue. If no match exists, draw an original outline using the same geometry. Record the role, file, author, licence, search terms and review owner. At each Tabler update check for a suitable upstream icon. Replace the drawing under its stable role and retest meaning, direction and contrast.

[Tabler Icons](https://tabler.io/icons)
[Functional images](https://www.w3.org/WAI/tutorials/images/functional/)

### Images and evidence

Choose an image when it answers a question more quickly than text. State the point in a caption so a reader knows what to look for.

#### Photography

Show the actual context and enough surrounding space to understand scale. Use natural colour and restrained lighting. Record consent, source, permitted uses and attribution. Do not present synthetic scenes as documentary evidence. Recheck the focal point in portrait, landscape and square crops.

#### Screenshots and diagrams

Use safe sample data. Remove sensitive information from the source before capture. Show enough navigation to locate the task. Keep text readable and repeat instructions outside the picture. Use a simple line drawing when the relationship matters more than surface detail.

#### Write the equivalent

For a review screen, ‘Two changes need review before you can send the report’ conveys the useful result. A decorative crop needs an empty alternative. Give complex evidence a short identification plus a nearby description or data table. Repeat the check in every translation.

[WAI image decisions](https://www.w3.org/WAI/tutorials/images/decision-tree/)
[Complex images](https://www.w3.org/WAI/tutorials/images/complex/)

### Charts people can check

Title the chart with the finding. Give units, period and source. Keep a readable route to the exact values, including when a pointer cannot reach a mark.

> Illustrative weekly review. Of 12 draft pages, 8 are approved, 3 need changes and 1 is waiting. The categories are mutually exclusive.

#### Choose the comparison

Use bars from zero for counts. Choose a line for change over time and a table for exact lookup. Mark gaps in a series. Keep axis text horizontal. Direct labels, line patterns and marker shapes distinguish series in monochrome. Use violet to draw attention to one result.

#### Let readers verify it

State the sample size, uncertainty and any exclusions. Include the same figures in accessible text or a table with labelled headers. Give interactive charts keyboard and touch alternatives for hover, zoom and range selection. Check the printed page in greyscale.

[Government Analysis Function chart guidance](https://analysisfunction.civilservice.gov.uk/policy-store/data-visualisation-charts/)

## Interaction

### Workspaces in every application

Use design D across desktop and web. Keep product marks, documents, diagrams, alarms and personal themes under the host’s control.

#### Find the task

Group the product name, horizontal navigation and status in the header. Keep menus quiet with clear open, hover and focus states. Protect access to safety commands during dialogs. Place a short context label above the main heading and the main action alongside it.

Underline the active workspace by three units in lime on dark or violet on light. Use a SemiBold name with an icon. Underline the active local view by three units in violet on a tinted surface. Keep its menu reachable.

At normal type size, workspace and local tabs measure 26 and 24 units high in Compact, 32 and 28 in Comfortable, 36 and 32 in Touch. Align them to the bottom. Include the space above in each target, keeping 48 units in Touch.

#### Act on a selection

Keep search and frequent commands close to the data. Put occasional and destructive commands in a named actions menu. Confirm irreversible changes. Show focus separately from the default command.

#### Read changing values

Align digits and show units. Give each slider one value and an accessible name. Keep corrections beside fields. Give plots a fine grid, direct labels, a legend and a text equivalent. Inset captions by 12 units on both sides to align with the toolbar.

[Keyboard interface](https://www.w3.org/WAI/ARIA/apg/practices/keyboard-interface/)

### One selection across views

Keep the same item selected across Images, Table and Data sheet. Use its stable identifier when sorting or switching views.

> The Table view shows Camera 01 at the desk. The inspector repeats the selected name and location.

#### Show what changed

Pin sortable headings. Mark the selected row with a four-unit bar, a quiet tint and a bold name. Show keyboard focus separately. Keep the selection, draft and scroll position when returning from a narrow detail view.

#### Give details room

Centre the workspace at a maximum width of 1,800 units. Leave a gap of 20 units before the inspector. Give it 340 to 456 units of width, 24 units of padding and a three-unit violet top edge. In narrow windows open details separately.

### Space follows the task

Size the experience from the space left after zoom, safe areas, sidebars and the on-screen keyboard. A large monitor can hold a narrow window.

> The same review moves from one active pane to a list and detail, then to a workspace with optional context. The selected draft stays open.

#### Start narrow

At 320 CSS pixels keep the title, content and primary route in one column. Move secondary commands into a labelled menu. Give an open detail a way back to its list. Preserve the selected row, scroll position and unsaved edits when the view changes. Allow a wide map or data grid to scroll within its own area.

#### Grow only when useful

Check the fit around 600, 840, 1200 and 1600 available logical units. Add navigation, detail or an inspector only if each pane remains usable in translation. On 4K and ultrawide displays let a canvas expand. Limit prose to its reading measure. Recheck landscape, split views and larger type.

[Android window size classes](https://developer.android.com/develop/ui/compose/layouts/adaptive/use-window-size-classes)
[WCAG reflow](https://www.w3.org/TR/WCAG22/#reflow)

### Shared edges

Give each shared edge one visible boundary. Use spacing from ‘Alignment and space’ to separate independent groups.

> A list sits on the left, with a preview above details on the right. One frame and a T-shaped divider keep the edges even. Three touching frames double the lines at the join.

#### Join related panes

If the workspace needs a frame, round only its outer corners. Draw a straight divider between adjacent panes. At a T, keep the main line continuous and end the branch flush against it. Keep fills, scroll bars and content clear of the join.

#### Separate cards and tools

Leave a clear gap between framed cards. A toolbar frame already defines its edge. An open toolbar may need one line above the content.

#### Make resizing clear

Extend the invisible target beyond the line. On hover, keyboard focus or drag, highlight that same divider without moving the panes or adding a parallel line. Retain control outlines and the focus treatment in ‘Input and focus’.

Use the border colour and contrast rules in ‘Four modes’. At 100%, 150% and 200% in each mode, check for even strokes and flush joins with no gaps, thick spots or projecting ends. Check that people can find and move the divider by keyboard, pointer and touch.

### Input and focus

Use desktop sizes until a device reports touch support or someone uses touch. Window size and pointer precision alone are insufficient.

> Minimum target size and gap in logical units. Compact uses 28 and 6, with 32 for actions, toggles and search. Comfortable uses 36 and 8. Touch uses 48 and 12.

#### Fit the hit area

With unknown or precise-only input, honour saved desktop sizes. For Automatic or Touch, use Comfortable unless the host defaults to Compact. Retain the saved choice. Touch-only devices require Touch. On hybrids, Automatic uses Touch and explicit choices apply. A mouse move leaves the layout in place.

Start control labels at 13 points for Compact, 14 for Comfortable and 16 for Touch. Centre each label in its segment. Share one divider. Let type and targets grow together.

#### Make keyboard focus visible

Follow reading order. Give focus a two-unit outline with a one-unit gap. Reserve room at scroll edges. Mark selection separately. Let Escape dismiss an overlay and return focus to its opener. Provide a way out of embedded views. Offer keyboard and tap alternatives to gestures. Let people cancel ordinary presses.

[Keyboard interaction](https://www.w3.org/WAI/ARIA/apg/practices/keyboard-interface/)
[Input criteria](https://www.w3.org/TR/WCAG22/#input-modalities)

### Feedback and motion

Name what is happening and what the person can do about it. A moving indicator is never the only way to follow progress.

#### Before and during an action

Keep a disabled action visible when it teaches the workflow. Explain what enables it. Identify a destructive target by name and offer undo or an explicit confirmation. During an operation, keep the caption outside the progress fill. Announce important milestones without reading out every frame.

> Reviewing page 8 of 12. You can pause the review.
>
> <span lang="de-DE">Seite 8 von 12 wird geprüft. Du kannst die Prüfung anhalten.</span>

#### After a change

Show a persistent outcome, including what was saved. Use a polite status for routine changes. Reserve interruption for urgent failures. Avoid time limits on recovery. Keep simultaneous issues visible.

#### Reduce movement

Use 120 ms for colour changes. Show short messages and safety changes immediately. With reduced motion, switch immediately, remove animated scrolling and replace continuous movement with static text. Provide a pause or stop control where automatic movement or updates could interfere with reading.

[Motion preferences](https://www.w3.org/TR/mediaqueries-5/#prefers-reduced-motion)
[Status messages](https://www.w3.org/TR/WCAG22/#status-messages)

### Reading in both directions

Language and direction are separate choices. Check the actual writing system and its expected reading order on the target platform.

#### Make direction explicit

Set the language and base direction on the document. Use logical start and end margins. Isolate inserted names, codes and amounts from the surrounding sentence. Mirror directional navigation where its meaning changes. Preserve artwork, numerals and the meaning of symbols such as media controls.

#### Test real text

Start with British English and German. Add expanded text, Arabic or Hebrew with embedded Latin codes, and Chinese, Japanese and Korean samples without spaces. Check line breaks, combining marks, input method composition, selection, cursor movement and spoken order. Switch language mid-edit and preserve the draft.

#### Decide by evidence

A translated catalogue alone cannot establish text support. The pinned egui 0.38.1 text engine has bidirectional limitations. Keep an affected locale on its tested rendering path until native checks pass. Record the platform, fonts and unresolved cases for each release.

[W3C direction](https://www.w3.org/International/questions/qa-html-dir)
[Isolation](https://www.w3.org/International/articles/inline-bidi-markup/)
[egui text engine](https://github.com/emilk/egui/blob/0.38.1/crates/epaint/src/text/text_layout.rs#L1567-L1570)

## Applications

### A review page

A task page should show the current object, its state and the next step before asking for a decision. A marketing page can open with a larger violet field and one descriptive link.

> Example review page. A reader sees the draft title and outstanding changes before choosing to review them. Saving the draft remains available.

#### Structure the route

Use a meaningful page title, a main heading, labelled navigation and a skip link past repeated controls. On the web prefer native links for navigation and buttons for actions. In an app give each action a stable identity across translations. Always keep an accessible name and a visible focus treatment.

#### Fix errors in place

Give fields persistent labels and format examples. After a failed submission move focus to a linked summary when several fields need attention. Repeat each message next to its field. Preserve all valid values, allow correction and offer another attempt.

[Form notifications](https://www.w3.org/WAI/tutorials/forms/notifications/)
[Error summaries](https://design-system.service.gov.uk/components/error-summary/)

### Reports and letters

Make the first page useful even when it arrives on its own. State the subject, the responsible person or team, the date and what the reader needs to do.

> A4 example. A dated letter asks for two figures to be checked by 8 March. The footer identifies the revision and page.

#### Set the page

Use A4 portrait for letters and most reports. Choose A4 landscape for wide tables or illustrations. Start with 20 mm margins and allow for binding. Set body text at 12 pt with 18 pt line spacing. Use a dark screen edition and white paper. Align the address with the body and allow for local envelope windows.

#### Keep long documents usable

Use H1 to H6 in order. Set all headings, including Contents, in #BD75FF on dark paper or #6720B0 on light paper. Use lime #B2EC5E for titles on violet covers. Underline links in blue.

Link the contents to each section. Keep headings with their first paragraph and repeat table headers. Caption charts and cite sources. Include the short title, revision and page number. Offer a reflowable alternative to the PDF.

[Accessible documents](https://www.gov.uk/guidance/publishing-accessible-documents)

### Spacing and tables

Keep a heading with the first lines that follow it. Leave the same clear gap before prose, a list, code or a table.

#### Set the spacing

Allow 24 pt before and 14 pt after H1 and Contents, 20 and 12 pt for H2, 16 and 10 pt for H3, and 14 and 10 pt for H4 to H6. At the top of a page omit the space above. Leave 14 pt below a document title.

#### Compare short values

> Review status. Eight pages are approved, three need changes and one awaits review. Numbers share a right edge.

Repeat the header with at least one row. Allow 8 pt at each side and 6 pt above and below the text. Alternate quiet fills. Separate rows with a 0.75 pt rule. Keep at least 0.25 mm after conversion. Leave the outside edges open.

#### Give long entries the full width

Group the identifier and short fields on one line. Keep them with the first line of the description below. Let the description use the full measure and continue across pages.

### Correspondence

Write a subject that identifies the work. Put the request and its deadline in the first paragraph. Give each link a useful name when read on its own.

#### A review request

> Comments on the draft by 4 March
>
> Please check the two revised figures by 4 March. Open the draft report to leave a comment. If you need longer, reply with a date that works for you.

> <span lang="de-DE">Rückmeldung zum Entwurf bis 4. März</span>
>
> <span lang="de-DE">Bitte prüfe die beiden geänderten Zahlen bis zum 4. März. Öffne den Berichtsentwurf, um einen Kommentar zu hinterlassen. Wenn du mehr Zeit brauchst, nenn mir einen passenden Termin.</span>

#### Decide what to include

State which draft you are sending and which file replaces an earlier version. Give a file type and size for a large attachment. Describe what the link opens. Confirm access before sharing a document and offer the recipient an alternative format.

[Link purpose](https://www.w3.org/TR/WCAG22/#link-purpose-in-context)

### Email signature

Use the sender’s name first and one way to reply. Keep the signature readable as plain text in long conversations.

> The signature reads Lucas Greuloch, greluc, lucas.greuloch@gmail.com. Keep the address underlined in rich text.

#### Choose a template

Use email/signature.html for the default dark signature or email/signature-light.html for the light version. For plain text, use email/signature.txt. Check the sender and link destination before saving. Keep the address visible, selectable and underlined in rich text.

#### Check a real message

Send a test to an account you control before use. Review it in a narrow preview, with remote content blocked and in a quoted reply. Check both colour schemes, high contrast and enlarged text. Keep the reading order when styles are stripped. Omit unverified titles, telephone numbers and promotional graphics.

[WCAG text resizing](https://www.w3.org/TR/WCAG22/#resize-text)

### Print and physical formats

Use a light reading surface for routine printing. A full violet cover suits a proofed publication. A small violet sender usually works better on office stationery.

#### Prepare the colour

Keep the shared digital values in sRGB. Ask the printer for the output profile, stock, trim, bleed and finishing requirements. Convert for that combination. A single CMYK recipe cannot represent every press and paper. Proof violet, lime, reversed lettering, fine rules and any domain signal at final size.

#### Labels and signs

Lead with the object or destination. Keep the identifier in live text beside a barcode or QR code and provide a human-readable route. Preserve the code’s required quiet zone. Keep brand colours away from official warnings and safety markings. Test scanning and readability at the intended distance and light level.

#### Check without colour

Print a greyscale copy. Confirm that headings, table structure, selected values and warnings remain distinct. Try the handout on uncoated stock and a common office printer. Offer a larger type version when the audience needs it.

[ICC output profiles](https://www.color.org/faqs/)
[Clear print guidance](https://www.communications.gov.uk/publication/accessibility-standards/)

### Social and small formats

Choose a single thought for the image. Put the full message, date, action and destination in the accompanying text so the post still works without the image.

> A wide announcement and a square crop retain the same reading edge. The sender and the essential message fit inside both frames.

#### Design for cropping

Prepare separate wide, square and portrait compositions. Start with a clear margin of one tenth of the shorter edge. Check actual preview crops, captions and platform controls before posting. Keep the wording short enough to read on a phone. Use a recognised product asset for an avatar only when its rules allow that crop.

#### Supply the context

Write a useful image alternative. Use short links with meaningful surrounding words. If a hashtag adds context, capitalise each word and place it last. Avoid strings of emoji. A sample post could read ‘You can now review a draft on your phone. Open the report and choose Review changes.’

[Accessible social communication](https://www.communications.gov.uk/publication/accessibility-standards/)

### Presentations

Use a 16 by 9 canvas. Let one point lead each slide. Start at 42 pt for the cover title, 32 pt for slide headings and 24 pt for body text. Keep essential text at least 18 pt.

> Title slides can carry the deep field. Content slides return to the reading surface and keep the same leading edge.

#### Pick a layout by purpose

Use title and chapter layouts to orient the audience, text and image layouts to explain, and comparison or data layouts to show evidence. Keep code editable and brief. On the closing slide state the decision or next step. Use the template for the intended mode and confirm the fonts on the presenting machine.

#### Check the room

Give every slide a distinct title and sensible reading order. Add alternatives to images and describe charts aloud. Check the dimmest projected area from the back row. Replace crowded slides with a second slide. Supply notes and a readable handout. Recheck reading order after each format conversion.

[PowerPoint accessibility](https://support.microsoft.com/en-gb/accessibility/powerpoint/make-your-powerpoint-presentations-accessible-to-people-with-disabilities)
[WAI presentation checklist](https://www.w3.org/WAI/teach-advocate/accessible-presentations/)

### Video and demonstrations

Introduce the task briefly, then show the result in context. Keep the sender small and move it away from captions, interpreters and essential interface details.

#### Plan for sound and silence

Record clean speech. Read important figures and describe the action and its outcome. Supply synchronised captions with speaker changes and meaningful sound cues. Review automatic captions against the recording. Provide a transcript and describe visual information that speech alone does not convey.

#### Keep the task in view

Use the same type and violet fields as the presentation. Zoom to a stable region before interacting. Leave enough time to read each message. Avoid rapid cuts, flashes and decorative motion. Keep controls operable with a keyboard and label playback speed, captions, pause and volume.

#### Check the final delivery

Review the published crop at phone size and in full screen. Watch once with sound off and once without the picture. Check that the demonstration still makes sense and that the transcript links to the same example.

[WAI audio and video guidance](https://www.w3.org/WAI/media/av/)

### References and user guides

A maintainer needs a testable rule. Someone who cannot open a preview needs a way to continue.

#### Technical documentation

Name the component, version and audience. Trace one request across the interface. Record inputs, limits, failure behaviour and the expected state after recovery. Give the maintainer a test they can repeat.

> If the title contains only spaces, the preview stays closed. Focus returns to the title field. The form retains the note.
>
> <span lang="de-DE">Besteht der Titel nur aus Leerzeichen, bleibt die Vorschau geschlossen. Der Fokus kehrt zum Titelfeld zurück. Die Anmerkung bleibt erhalten.</span>

#### User manuals

Start with the task and what the reader needs. Use the exact control labels. Give one action per step, then describe the result. When a step fails, explain what the reader can do and which entries the form keeps.

> Enter a title and choose ‘Preview draft’ again. Your note is still there.
>
> <span lang="de-DE">Gib einen Titel ein und wähle „Vorschau öffnen“. Deine Anmerkung bleibt erhalten.</span>

#### Keep both editions current

Choose portrait or landscape in documents/technical or documents/guide. Use landscape for a wide plan. Link the revision to its evidence. Repeat the test in both languages and ask a new reader to finish the task unaided.

[ISO/IEC/IEEE 42010](https://www.iso.org/standard/74393.html)
[ISO/IEC/IEEE 26514](https://www.iso.org/standard/77451.html)
[IEC/IEEE 82079-1](https://webstore.iec.ch/en/publication/29075)

### Drawings and connections

Choose A4 portrait, A4 landscape or A3 landscape in drawings/. These training sheets give no manufacturing or wiring instructions.

> DEMO-E02, revision A, training only. View J1 from the mating side with the key up. Pins 1 to 3 run left to right. A runs from J1.1 to J2.1 via open contact S1. B links J1.2 to J2.2 directly. C links J1.3 to J2.3 directly.

#### Mechanical drawings

State view, units and scale. Use light lines in dark PDF previews. Keep CAD geometry and paper proofs black on white. Preserve coordinates when translating into a right-to-left language.

#### Circuit diagrams and connection schedules

Mark diagrams NTS for ‘not to scale’. Use approved engineering symbols. Match terminal identifiers and paths across diagram, schedule and text. Check the viewing side and key position against the manufacturer’s drawing.

#### Record each revision

Link each sheet and revision to its reference. Record changes, reviews, approvals and dates. Proof at actual size. Include a text equivalent.

[ISO 5457](https://www.iso.org/standard/29017.html)
[ISO 7200](https://www.iso.org/standard/35446.html)
[IEC 61082-1](https://webstore.iec.ch/en/publication/4469)
[IEC 61666](https://webstore.iec.ch/en/publication/5705)

## Stewardship

### Introducing Flieder

Move one complete task at a time. A person should be able to finish it with the same commands, familiar data and clearer feedback.

#### Choose the source

Use the versioned Flieder design tokens for hand-off to another language or design tool. Use the distributed CSS on the web. In egui, supply the brand default or the person’s chosen theme through Flieder UI. Keep stable role names and record the revision and tested outputs.

#### Protect existing work

Compare a real catalogue and saved themes before and after the change. Let people switch themes and restore the brand default without losing their own packs. Preserve mode, language, text size, reduced motion and system preferences. Check contrast and focus with each choice.

#### Review a proposed change

Show the owner the problem, one real example, affected roles, accessible alternatives and a way to revert. Record the decision, update the shared source and regenerate all affected formats. Keep a dated record of the proof and the person who reviewed it.

[Design token format](https://www.designtokens.org/tr/2025.10/format/)

### Before distribution

The owner sets the brand rules. The person responsible for each product or publication verifies the complete experience. Linked guidance informs these decisions.

#### Identity and copy

Check the sender, spelling, clear space and approved assets. Confirm permissions and required notices. Read every action and deadline in context in both reference languages. Ask a reader to explain what changes and how to recover.

#### Interaction and access

Require WCAG 2.2 AA across complete web journeys. Apply WCAG2ICT guidance and review relevant EN 301 549 requirements for software and documents. Test all four modes, system colours, 200% text, 400% web zoom, touch, pointer and keyboard. Complete the task with a screen reader. A colour test cannot establish conformance.

#### Files and fallback

Verify source links, tags, language, reading order and text extraction in the final file. Test with the target reader, printer or projector. Keep a usable alternative. Record unresolved checks with an owner and withhold affected claims until the checks pass.

[WCAG 2.2](https://www.w3.org/TR/WCAG22/)
[WCAG2ICT](https://www.w3.org/TR/wcag2ict-22/)
[EN 301 549](https://www.etsi.org/deliver/etsi_en/301500_301599/301549/04.01.01_60/en_301549v040101p.pdf)

### Assets and permissions

Use the repository assets with their accompanying terms. Keep a record of the original source for every new asset and obtain separate permission for product artwork.

#### Typography

Noto Sans Regular and SemiBold are the reading faces. Copyright 2022 The Noto Project Authors. The greluc lettering uses Plus Jakarta Sans and LucWerk uses Archivo. All three font families use the SIL Open Font License 1.1. Keep the notices with redistributed fonts.

#### Icons

The examples use the Tabler Outline set from release 3.63.0 under the MIT licence. The full notice is with the icon assets and in both PDF editions. Keep the notice with redistributed icons. Record the origin and licence of each original extension separately.

#### Reuse

Agree use of the greluc and LucWerk marks with the owner. A library licence alone does not establish endorsement or trade mark clearance. The cover is an AI-generated illustration. Use a verified drawing for production.

[Noto licence](https://openfontlicense.org/open-font-license-official-text/)
[Tabler source](https://github.com/tabler/tabler-icons/releases/tag/v3.63.0)
[Tabler licence](https://github.com/tabler/tabler-icons/blob/main/LICENSE)
