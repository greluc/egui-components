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
        if bytes.is_empty() {
            job = LayoutJob::simple_format(String::new(), format.clone());
        } else {
            let (levels, runs) = paragraph.visual_runs(bytes);
            for run in runs {
                let rtl = levels.get(run.start).is_some_and(Level::is_rtl);
                let text = paragraph.text.split_at(run.end).0.split_at(run.start).1;
                if rtl {
                    // Shape each word in logical order, independently of the face used for spaces.
                    for (start, word) in text.split_word_bound_indices().rev() {
                        append(&mut job, format, word, true);
                        if let Some(base) = selection_offset {
                            clusters.extend(word.grapheme_indices(true).rev().map(
                                |(index, grapheme)| {
                                    Cluster::new(base + run.start + start + index, grapheme, true)
                                },
                            ));
                        }
                    }
                } else {
                    append(&mut job, format, text, false);
                    if let Some(base) = selection_offset {
                        clusters.extend(text.grapheme_indices(true).map(|(index, grapheme)| {
                            Cluster::new(base + run.start + index, grapheme, false)
                        }));
                    }
                }
            }
        }
        Self {
            galley: ui.painter().layout_job(job),
            clusters,
            right: paragraph.paragraph_level.is_rtl(),
            hard_break: false,
        }
    }
}

fn append(job: &mut LayoutJob, format: &TextFormat, text: &str, rtl: bool) {
    let start = ByteIndex(job.text.len());
    if rtl {
        job.text.extend(
            text.chars()
                .map(|ch| unicode_bidi_mirroring::get_mirrored(ch).unwrap_or(ch)),
        );
    } else {
        job.text.push_str(text);
    }
    // Adjacent sections with the same format must remain separate shaping runs.
    job.sections.push(LayoutSection::new(
        start..ByteIndex(job.text.len()),
        format.clone(),
    ));
}
