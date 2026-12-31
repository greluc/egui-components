# Icons

Use [Tabler Icons](https://tabler.io/icons) outline for interface actions,
navigation, notices, web and slides. The [local subset](../crates/flieder-egui/assets/tabler/) is from
[Tabler v3.63.0](https://github.com/tabler/tabler-icons/releases/tag/v3.63.0),
npm `@tabler/icons`, directory `icons/outline`. Keep the [MIT notice](../crates/flieder-egui/assets/tabler/LICENSE)
with distributed copies, including inline paths. The original package has
SHA-512 integrity `sha512-r4mLjJeDReV3eTjfX2EHiaD7tP0k/5QkoOlBFAdmg+xQKWBVQ0hLvH/LVts6apcgV4cccvz0DYzt36rJa1C6WA==`.

| Meaning | Outline names |
| --- | --- |
| Navigation | `arrow-left`, `arrow-right`, `chevron-down`, `menu-2`, `layout-sidebar`, `external-link` |
| Status | `info-circle`, `circle-check`, `alert-triangle`, `alert-circle` |
| Preferences | `sun`, `moon`, `contrast`, `device-desktop`, `language`, `adjustments-horizontal` |
| Commands and files | `check`, `x`, `copy`, `download`, `search`, `file-text` |

Draw within the 24 × 24 view box. Retain round caps and joins, a two-unit
stroke, `currentColor` and no fill. Start at 24 logical units and test at
actual scale. Keep the larger [target size](../docs/design/README.md#input-and-states).
Use a text label with a recognisable verb. A decorative inline SVG is
hidden from assistive technology. A standalone actionable icon needs an
accessible name on its button and a discoverable visible equivalent.
Never expose a private-use glyph as the control name. Mirror back and
forward in RTL. Keep literal directions on maps and equipment unchanged.

With `flieder-egui/icons` use the [typed register](../crates/flieder-egui/src/icons.rs).
Its 54 roles use unmodified outlines from the same Tabler 3.63.0 package.
`Icon::MoreActions.button(ui, id, label, IconSize::Medium)?` gives the
ellipsis a localised name. Use `Icon::Submenu.paint` for decoration and
`icons::LICENCE` for the notice. Keep emergency stop, power, railway
symbols and logos in the host.

For additional artwork, load trusted bytes through [the icons feature](../docs/design/integrations.md).
For the web see the [two status glyphs](../web/index.html). Technical circuit
symbols carry a defined engineering meaning. Keep those, registered safety
signs and existing logos separate from the interface icon library.

## Workspace navigation

Pair each outline with a visible, localised label. The host chooses the
label and keeps the tab identity independent of the icon and the wording.
Keep these outlines upright in both reading directions. At a narrow
[scroll edge](../docs/design/navigation.md#workspace-and-local-tabs),
the outline can stand alone until the full tab comes into view.

| Meaning | Rust role | Tabler outline |
| --- | --- | --- |
| Browse folders | `Icon::Browse` | `folder` |
| Compare revisions | `Icon::Compare` | `file-diff` |
| Query a database | `Icon::Query` | `database-search` |
| Language and localisation | `Icon::Language` | `language` |
| Tags | `Icon::Tags` | `tags` |
| Search | `Icon::Search` | `search` |
| Objects | `Icon::Object` | `cube` |
| Audio | `Icon::Sound` | `volume` |
| People | `Icon::Person` | `user` |
| Application windows | `Icon::NewWindow` | `app-window` |

## Missing artwork

Search the current Tabler catalogue by the task, object, verbs and synonyms.
Record the unmatched meaning and rejected candidates before drawing an
original outline. Use the same grid, stroke and optical size. Check its
meaning with users, dark and light contrast, clipping at 16, 20, 24 and 32,
and RTL behaviour. Store the source SVG under `custom/` with a stable
semantic ID. Record the owner, source licence, version checked, localised
names, mirror rule and review link in this register.

At every Tabler upgrade and Flieder release, compare all open entries against
the latest upstream catalogue. Once a match exists, bind the same semantic
ID to the upstream path, update licences and snapshots, test every consuming
medium, remove the substitute and close the entry. No substitute is needed
for the current inventory.
