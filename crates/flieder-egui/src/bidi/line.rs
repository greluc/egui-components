use std::ops::Range;
use std::sync::Arc;

use egui::epaint::text::{ByteIndex, LayoutJob, LayoutSection, TextFormat};
use egui::{Galley, Ui};
use unicode_bidi::{Level, ParagraphBidiInfo};
use unicode_segmentation::UnicodeSegmentation as _;

use super::cluster::Cluster;

pub(super) struct Line {
    pub(super) galley: Arc<Galley>,
    pub(super) clusters: Vec<Cluster>,
    pub(super) right: bool,
    pub(super) hard_break: bool,
}

impl Line {
    pub(super) fn shape(
        ui: &Ui,
        paragraph: &ParagraphBidiInfo<'_>,
        bytes: Range<usize>,
        format: &TextFormat,
        selection_offset: Option<usize>,
    ) -> Self {
        let mut job = LayoutJob::default();
        let mut clusters = Vec::new();
        if !bytes.is_empty() {
            let (levels, runs) = paragraph.visual_runs(bytes);
            for run in runs {
                let rtl = levels.get(run.start).is_some_and(Level::is_rtl);
                let text = paragraph.text.split_at(run.end).0.split_at(run.start).1;
                if rtl {
                    // Shape each word in logical order, independently of the face used for spaces.
                    for word in text.split_word_bounds().rev() {
                        append(&mut job, format, word, true);
                    }
                } else {
                    append(&mut job, format, text, false);
                }
                if let Some(base) = selection_offset {
                    let graphemes = text
                        .grapheme_indices(true)
                        .filter(|(_, grapheme)| !grapheme.starts_with(directional_control))
                        .map(|(index, grapheme)| {
                            Cluster::new(base + run.start + index, grapheme, rtl)
                        });
                    if rtl {
                        clusters.extend(graphemes.rev());
                    } else {
                        clusters.extend(graphemes);
                    }
                }
            }
        }
        if job.sections.is_empty() {
            job = LayoutJob::simple_format(String::new(), format.clone());
        }
        Self {
            galley: ui.painter().layout_job(job),
            clusters,
            right: paragraph.paragraph_level.is_rtl(),
            hard_break: false,
        }
    }
}

// These marks affect resolved levels but occupy no visual or pointer space.
pub(super) const fn directional_control(ch: char) -> bool {
    use unicode_bidi::format_chars::{ALM, FSI, LRE, LRI, LRM, LRO, PDF, PDI, RLE, RLI, RLM, RLO};

    matches!(
        ch,
        ALM | FSI | LRE | LRI | LRM | LRO | PDF | PDI | RLE | RLI | RLM | RLO
    )
}

fn append(job: &mut LayoutJob, format: &TextFormat, text: &str, rtl: bool) {
    let start = ByteIndex(job.text.len());
    let visible = text.chars().filter(|ch| !directional_control(*ch));
    if rtl {
        job.text
            .extend(visible.map(|ch| unicode_bidi_mirroring::get_mirrored(ch).unwrap_or(ch)));
    } else {
        job.text.extend(visible);
    }
    // Adjacent sections with the same format must remain separate shaping runs.
    let end = ByteIndex(job.text.len());
    if start < end {
        job.sections
            .push(LayoutSection::new(start..end, format.clone()));
    }
}
