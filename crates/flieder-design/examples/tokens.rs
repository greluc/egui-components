//! Streams the public greluc roles to the portable token exporter.

use std::error::Error;
use std::io::{self, Write};

use flieder_design::document::{Heading, SHEET_TITLE, TABLE};
use flieder_design::{ControlRole, Density, Mode, Palette, Rgb, Viewport, metrics};

fn colour(output: &mut impl Write, name: &str, value: Rgb) -> io::Result<()> {
    let Rgb { red, green, blue } = value;
    writeln!(output, "{name} #{red:02X}{green:02X}{blue:02X}")
}

fn controls(output: &mut impl Write, name: &str, density: Density) -> io::Result<()> {
    let label = density.size(ControlRole::Action).label;
    writeln!(output, "controls.{name}.label {label}")?;
    for (role, control) in [
        ("action", ControlRole::Action),
        ("toolbar", ControlRole::Toolbar),
        ("workspace-tab", ControlRole::WorkspaceTab),
        ("panel-tab", ControlRole::PanelTab),
        ("text-segment", ControlRole::TextSegment),
        ("numeric-segment", ControlRole::NumericSegment),
        ("search", ControlRole::Search),
        ("table-row", ControlRole::TableRow),
    ] {
        let size = density.size(control);
        writeln!(output, "controls.{name}.{role}.visual {}", size.visual)?;
        writeln!(output, "controls.{name}.{role}.target {}", size.target)?;
    }
    Ok(())
}

fn document_layout(output: &mut impl Write) -> io::Result<()> {
    for (role, heading) in [
        ("headings.title", Heading::Title),
        ("headings.h1", Heading::H1),
        ("headings.h2", Heading::H2),
        ("headings.h3", Heading::H3),
        ("headings.h4", Heading::H4),
        ("headings.h5", Heading::H5),
        ("headings.h6", Heading::H6),
        ("contents", Heading::Contents),
    ] {
        let spacing = heading.spacing();
        writeln!(output, "document.{role}.before {}pt", spacing.before)?;
        writeln!(output, "document.{role}.after {}pt", spacing.after)?;
    }
    writeln!(
        output,
        "document.sheetTitle.sizePt {}pt",
        SHEET_TITLE.size_pt
    )?;
    writeln!(
        output,
        "document.sheetTitle.lineHeightPt {}pt",
        SHEET_TITLE.line_height_pt
    )?;
    writeln!(output, "document.sheetTitle.gapMm {}mm", SHEET_TITLE.gap_mm)?;
    writeln!(
        output,
        "document.sheetTitle.reservedMm {}mm",
        SHEET_TITLE.reserved_mm
    )?;
    writeln!(output, "document.table.paddingX {}pt", TABLE.padding_x)?;
    writeln!(output, "document.table.paddingY {}pt", TABLE.padding_y)?;
    writeln!(output, "document.table.rule {}pt", TABLE.rule)
}

fn document_colours(output: &mut impl Write, mode: Mode) -> io::Result<()> {
    let name = mode.token_name();
    let table = mode.document_table();
    for (role, value) in [
        ("heading", table.heading),
        ("header", table.header),
        ("text", table.text),
        ("paper", table.paper),
        ("stripe", table.stripe),
        ("divider", table.divider),
        ("firstRow", table.row(0)),
        ("secondRow", table.row(1)),
    ] {
        colour(output, &format!("document.modes.{name}.{role}"), value)?;
    }
    Ok(())
}

fn neutral_status(output: &mut impl Write, mode: Mode) -> io::Result<()> {
    let palette = Palette::new(mode, Rgb::VIOLET);
    let name = mode.token_name();
    let mut role = |key: &str, value| colour(output, &format!("neutralStatus.{name}.{key}"), value);
    role("error", palette.error)?;
    role("success", palette.success)?;
    role("warning", palette.warning)?;
    if let Some(marker) = palette.error_marker() {
        role("error-mark", marker.ink)?;
        role("error-surface", marker.fill)?;
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut output = io::stdout().lock();
    document_layout(&mut output)?;
    colour(&mut output, "brand.field", Rgb::AUBERGINE)?;
    colour(&mut output, "brand.on-field", Rgb::WHITE)?;
    colour(&mut output, "brand.highlight", Rgb::LIME)?;
    writeln!(output, "motion.standard {}ms", metrics::TRANSITION_MS)?;
    for (name, value) in [
        ("type.ui-small", metrics::SUPPORT),
        ("type.ui-body", metrics::BODY),
        ("type.ui-heading", metrics::HEADING),
        ("type.ui-title", metrics::WORKSPACE_TITLE),
        ("type.ui-detail", metrics::DETAIL_TITLE),
        ("shape.inspector", metrics::INSPECTOR_EDGE),
        ("workspace.gap", metrics::WORKSPACE_GAP),
        ("shape.radius", metrics::CONTROL_RADIUS),
        ("shape.tab-workspace", metrics::WORKSPACE_TAB),
        ("shape.tab-panel", metrics::PANEL_TAB),
        ("shape.focus", metrics::FOCUS_WIDTH),
        ("shape.clearance", metrics::FOCUS_GAP),
    ] {
        writeln!(output, "{name} {value}")?;
    }
    writeln!(output, "workspace.caption {}", metrics::PANEL_INSET)?;
    writeln!(output, "workspace.inset {}", metrics::INSPECTOR_INSET)?;
    for (name, value) in [
        ("min", metrics::INSPECTOR_MIN),
        ("max", metrics::INSPECTOR_MAX),
        ("limit", metrics::WORKSPACE_LIMIT),
    ] {
        writeln!(output, "workspace.{name} {value}")?;
    }
    for (name, density) in [
        ("compact", Density::Compact),
        ("comfortable", Density::Comfortable),
        ("touch", Density::Touch),
    ] {
        writeln!(output, "target.{name} {}", density.target())?;
        writeln!(output, "gap.{name} {}", density.gap())?;
        controls(&mut output, name, density)?;
    }
    writeln!(output, "shape.row-marker {}", metrics::SELECTION_WIDTH)?;
    let names = ["medium", "expanded", "large", "wide"];
    for (name, width) in names.into_iter().zip(Viewport::THRESHOLDS) {
        writeln!(output, "viewport.{name} {width}")?;
    }
    for mode in Mode::ALL {
        document_colours(&mut output, mode)?;
        neutral_status(&mut output, mode)?;
        let name = mode.token_name();
        let p = Palette::brand(mode);
        p.validate()?;
        let publication = [
            ("document-heading", mode.document_heading()),
            ("document-link", mode.document_link()),
        ];
        for (role, value) in publication.into_iter().chain(p.roles()) {
            colour(&mut output, &format!("modes.{name}.{role}"), value)?;
        }
    }
    Ok(())
}
