use std::sync::Arc;

use egui::accesskit::{Role, TextDirection};
use egui::epaint::text::{ByteIndex, LayoutJob, TextFormat};
use egui::{
    Atom, AtomKind, Button, FontSelection, Galley, IntoSizedResult, Label, Rect, Response,
    RichText, SizedAtomKind, Ui, WidgetText,
};
use unicode_bidi::{BidiClass, ParagraphBidiInfo};
use unicode_linebreak::BreakOpportunity;
use unicode_segmentation::UnicodeSegmentation as _;

use super::cluster::{self, Cluster};
use super::line::Line;
use super::selection;
use crate::Action;

fn needs_layout(text: &str) -> bool {
    !text.is_ascii()
        && text.chars().any(|ch| {
            matches!(
                unicode_bidi::bidi_class(ch),
                BidiClass::R | BidiClass::AL | BidiClass::RLE | BidiClass::RLO | BidiClass::RLI
            )
        })
}

impl Action<'_> {
    pub(crate) fn caption(label: impl Into<WidgetText>) -> Button<'static> {
        let label = label.into();
        if !needs_layout(label.text()) {
            return Button::new(label);
        }
        Button::new(Atom {
            shrink: true,
            kind: AtomKind::closure(move |ui, args| {
                let job = label.into_layout_job(ui.style(), args.fallback_font, ui.text_valign());
                let galley = layout(ui, job, args.available_size.x, None);
                IntoSizedResult {
                    intrinsic_size: galley.intrinsic_size(),
                    sized: SizedAtomKind::Text(galley),
                }
            }),
            ..Atom::default()
        })
    }
}

/// Shows a wrapping heading with its full logical name and the host's heading style.
pub fn heading(ui: &mut Ui, text: impl Into<RichText>) -> Response {
    let response = label(ui, text.into().heading());
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(Role::Heading);
        if let Some(name) = node.value().map(str::to_owned) {
            node.set_label(name);
            node.clear_value();
        }
    });
    response
}

/// Shows a wrapping label with paragraph direction resolved from the supplied text.
/// Pass the logical source and install the host's script fonts before layout.
pub fn label(ui: &mut Ui, text: impl Into<RichText>) -> Response {
    let text = text.into();
    if !needs_layout(text.text()) {
        return ui.add(Label::new(text).wrap());
    }
    let rtl = unicode_bidi::get_base_direction(text.text()) == unicode_bidi::Direction::Rtl;
    let job = WidgetText::from(text).into_layout_job(
        ui.style(),
        FontSelection::Default,
        ui.text_valign(),
    );
    let mut clusters = Vec::new();
    let selection = ui
        .style()
        .interaction
        .selectable_labels
        .then_some(&mut clusters);
    let galley = layout(ui, job, ui.available_width(), selection);
    let response = selection::show(ui, galley, &clusters);
    if rtl {
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_text_direction(TextDirection::RightToLeft);
        });
    }
    response
}

fn layout(
    ui: &Ui,
    job: Arc<LayoutJob>,
    width: f32,
    mut selection: Option<&mut Vec<Cluster>>,
) -> Arc<Galley> {
    let format = job.format_at_byte(ByteIndex(0));
    let mut lines = Vec::new();
    let mut offset = 0;
    for text in job.text.split('\n') {
        let paragraph = ParagraphBidiInfo::new(text, None);
        wrap(
            ui,
            &paragraph,
            format,
            width.max(1.0),
            selection.is_some().then_some(offset),
            &mut lines,
        );
        offset += text.len() + 1;
        if let Some(last) = lines.last_mut() {
            last.hard_break = offset <= job.text.len();
        }
    }

    let rows: Vec<_> = lines.iter().map(|line| Arc::clone(&line.galley)).collect();
    let mut galley = Galley::concat(job, &rows, ui.pixels_per_point());
    let right = galley.rect.right();
    galley.mesh_bounds = Rect::NOTHING;
    for (row, mut line) in galley.rows.iter_mut().zip(lines) {
        row.ends_with_newline = line.hard_break;
        if line.right {
            row.pos.x = right - row.size.x;
        }
        galley.mesh_bounds |= row.visuals.mesh_bounds.translate(row.pos.to_vec2());
        if let Some(clusters) = &mut selection {
            cluster::place(row, &mut line.clusters, &galley.job.text);
            clusters.append(&mut line.clusters);
        }
    }
    Arc::new(galley)
}

fn wrap(
    ui: &Ui,
    paragraph: &ParagraphBidiInfo<'_>,
    format: &TextFormat,
    width: f32,
    offset: Option<usize>,
    lines: &mut Vec<Line>,
) {
    let shape = |bytes| Line::shape(ui, paragraph, bytes, format, offset);
    let text = paragraph.text;
    let full = shape(0..text.len());
    if full.galley.size().x <= width || text.is_empty() {
        lines.push(full);
        return;
    }
    let fits = |bytes| {
        Line::shape(ui, paragraph, bytes, format, None)
            .galley
            .size()
            .x
            <= width
    };
    let mut start = 0;
    let mut previous = 0;
    for (end, opportunity) in unicode_linebreak::linebreaks(text) {
        let base_start = start;
        if !fits(start..end) {
            if previous > start {
                lines.push(shape(start..previous));
                start = previous;
            }
            if previous == base_start || !fits(start..end) {
                let word = text.split_at(end).0.split_at(start).1;
                let base = start;
                let mut last = start;
                for (index, grapheme) in word.grapheme_indices(true) {
                    let next = base + index + grapheme.len();
                    if last > start && !fits(start..next) {
                        lines.push(shape(start..last));
                        start = last;
                    }
                    last = next;
                }
            }
        }
        if opportunity == BreakOpportunity::Mandatory {
            lines.push(shape(start..end));
            start = end;
        }
        previous = end;
    }
}
