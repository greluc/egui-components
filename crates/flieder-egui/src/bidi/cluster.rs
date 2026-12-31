use std::ops::Range;

use egui::Rect;
use egui::epaint::text::PlacedRow;

pub(super) struct Cluster {
    pub(super) bytes: Range<usize>,
    pub(super) rect: Rect,
    pub(super) rtl: bool,
}

impl Cluster {
    pub(super) const fn new(start: usize, grapheme: &str, rtl: bool) -> Self {
        Self {
            bytes: start..start + grapheme.len(),
            rect: Rect::NOTHING,
            rtl,
        }
    }

    fn starts_with(&self, text: &str, glyph: char) -> bool {
        text.get(self.bytes.clone()).is_some_and(|part| {
            let letter = if self.rtl {
                unicode_bidi_mirroring::get_mirrored(glyph).unwrap_or(glyph)
            } else {
                glyph
            };
            part.starts_with(letter)
        })
    }
}

// The first logical character of a ligature is at the far end of an RTL cluster group.
fn coverage(clusters: &[Cluster], text: &str, glyph: char, next: Option<char>) -> usize {
    if clusters.first().is_some_and(|first| first.rtl) {
        clusters
            .iter()
            .take_while(|cluster| cluster.rtl)
            .position(|cluster| cluster.starts_with(text, glyph))
            .map_or(1, |index| index + 1)
    } else {
        let run = clusters.iter().take_while(|cluster| !cluster.rtl);
        next.and_then(|letter| {
            run.skip(1)
                .position(|cluster| cluster.starts_with(text, letter))
        })
        .map_or_else(
            || clusters.iter().take_while(|cluster| !cluster.rtl).count(),
            |index| index + 1,
        )
    }
}

pub(super) fn place(row: &PlacedRow, clusters: &mut [Cluster], text: &str) {
    // Use the rounded positions of the painted glyphs on both sides of each boundary.
    let mut glyphs = row
        .glyphs
        .iter()
        .filter(|glyph| glyph.advance_width > 0.0)
        .peekable();
    let mut remaining = clusters;
    while let Some(glyph) = glyphs.next() {
        if remaining.is_empty() {
            break;
        }
        let next = glyphs.peek();
        let count = coverage(remaining, text, glyph.chr, next.map(|g| g.chr));
        let (covered, rest) = remaining.split_at_mut(count);
        let mut left = row.pos.x + glyph.pos.x;
        let right = row.pos.x + next.map_or(row.size.x, |g| g.pos.x);
        let width = (right - left) / f32::from(u16::try_from(count).unwrap_or(u16::MAX));
        for cluster in covered {
            cluster.rect = row.rect();
            cluster.rect.min.x = left;
            left += width;
            cluster.rect.max.x = left;
        }
        remaining = rest;
    }
}
