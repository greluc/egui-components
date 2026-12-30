//! Streams the public greluc roles to the portable token exporter.

use std::error::Error;
use std::io::{self, Write};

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

fn main() -> Result<(), Box<dyn Error>> {
    let mut output = io::stdout().lock();
    colour(&mut output, "brand.field", Rgb::AUBERGINE)?;
    colour(&mut output, "brand.on-field", Rgb::WHITE)?;
    colour(&mut output, "brand.highlight", Rgb::LIME)?;
    writeln!(output, "motion.standard {}ms", metrics::TRANSITION_MS)?;
    for (name, value) in [
        ("type.ui-small", metrics::SUPPORT),
        ("type.ui-body", metrics::BODY),
        ("type.ui-heading", metrics::HEADING),
        ("shape.radius", metrics::CONTROL_RADIUS),
        ("shape.focus", metrics::FOCUS_WIDTH),
        ("shape.clearance", metrics::FOCUS_GAP),
    ] {
        writeln!(output, "{name} {value}")?;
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
    let names = ["medium", "expanded", "large", "wide"];
    for (name, width) in names.into_iter().zip(Viewport::THRESHOLDS) {
        writeln!(output, "viewport.{name} {width}")?;
    }
    for mode in Mode::ALL {
        let name = mode.token_name();
        let p = Palette::brand(mode);
        p.validate()?;
        for (role, value) in [
            ("canvas", p.canvas),
            ("panel", p.panel),
            ("control", p.control),
            ("selection", p.selection),
            ("text", p.text),
            ("secondary", p.secondary),
            ("border", p.border),
            ("accent", p.accent),
            ("accent-fill", p.accent_fill),
            ("on-accent", p.on_accent),
            ("warning", p.warning),
            ("error", p.error),
            ("success", p.success),
        ] {
            colour(&mut output, &format!("modes.{name}.{role}"), value)?;
        }
    }
    Ok(())
}
