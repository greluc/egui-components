use egui::text::{LayoutJob, TextFormat};
use egui::{Stroke, TextStyle, Ui};
use std::ops::Range;

/// A host-supplied span guarded by its expected text.
/// Starts count Unicode scalar values from zero, matching the native editor.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Annotation<'a> {
    start: usize,
    expected: &'a str,
    error: Option<&'a str>,
}

impl<'a> Annotation<'a> {
    /// Highlights the expected text beginning at the supplied position.
    pub const fn highlight(start: usize, expected: &'a str) -> Self {
        Self {
            start,
            expected,
            error: None,
        }
    }

    /// Underlines an error and links its translated correction to the field.
    pub const fn error(start: usize, expected: &'a str, message: &'a str) -> Self {
        Self {
            start,
            expected,
            error: Some(message),
        }
    }

    fn bytes(self, text: &str) -> Option<Range<usize>> {
        if self.expected.is_empty() || self.error.is_some_and(|message| message.trim().is_empty()) {
            return None;
        }
        let (start, _) = text.char_indices().nth(self.start)?;
        let tail = text.get(start..)?;
        if !tail.starts_with(self.expected) {
            return None;
        }
        Some(start..start + self.expected.len())
    }
}

pub(super) fn corrections(text: &str, marks: &[Annotation<'_>]) -> String {
    let mut messages = String::new();
    for mark in marks {
        if let Some(message) = mark.error
            && mark.bytes(text).is_some()
        {
            if !messages.is_empty() {
                messages.push('\n');
            }
            messages.push_str(message);
        }
    }
    messages
}

#[derive(Clone, Copy)]
struct Boundary {
    byte: usize,
    error: bool,
    opens: bool,
}

fn boundaries(text: &str, marks: &[Annotation<'_>]) -> Vec<Boundary> {
    let mut points = Vec::new();
    for mark in marks {
        if let Some(span) = mark.bytes(text) {
            let error = mark.error.is_some();
            points.push(Boundary {
                byte: span.start,
                error,
                opens: true,
            });
            points.push(Boundary {
                byte: span.end,
                error,
                opens: false,
            });
        }
    }
    points.sort_unstable_by_key(|point| point.byte);
    points
}

pub(super) fn layout(ui: &Ui, text: &str, marks: &[Annotation<'_>], width: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = width;
    job.keep_trailing_whitespace = true;
    let font = TextStyle::Body.resolve(ui.style());
    let mut plain = TextFormat::simple(font, ui.visuals().text_color());
    plain.line_height =
        Some(ui.text_style_height(&TextStyle::Body) + ui.spacing().extra_text_line_spacing);
    let mut start = 0;
    let mut highlights = 0_usize;
    let mut errors = 0_usize;
    for point in boundaries(text, marks) {
        if start < point.byte
            && let Some(part) = text.get(start..point.byte)
        {
            let mut format = plain.clone();
            if highlights > 0 {
                format.background = ui.visuals().selection.bg_fill;
                format.color = ui.visuals().selection.stroke.color;
            }
            if errors > 0 {
                format.underline = Stroke::new(1.0, ui.visuals().error_fg_color);
            }
            job.append(part, 0.0, format);
        }
        let count = if point.error {
            &mut errors
        } else {
            &mut highlights
        };
        if point.opens {
            *count += 1;
        } else {
            *count -= 1;
        }
        start = point.byte;
    }
    if let Some(tail) = text.get(start..) {
        job.append(tail, 0.0, plain);
    }
    job
}
