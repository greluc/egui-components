use std::ops::Range;

use egui::{Rect, ScrollArea, Ui};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Restore {
    #[default]
    None,
    First,
    Active,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Viewport {
    first: usize,
    offset: f32,
    stride: f32,
    height: f32,
    width: f32,
    restore: Restore,
    pub reveal: bool,
}

impl Viewport {
    pub(super) const fn first(&self) -> usize {
        self.first
    }

    pub(super) const fn restore(&mut self, first: Option<usize>, keep_active: bool) {
        if let Some(first) = first {
            self.first = first;
        }
        self.restore = if keep_active {
            Restore::Active
        } else {
            Restore::First
        };
    }

    pub(super) fn follow_resize(&mut self, width: f32, height: f32, stride: f32) {
        self.reveal |= (width - self.width).abs() > f32::EPSILON
            || (height - self.height).abs() > f32::EPSILON
            || (stride - self.stride).abs() > f32::EPSILON;
        self.width = width;
    }

    pub(super) fn area(
        &mut self,
        ui: &mut Ui,
        height: f32,
        stride: f32,
        index: usize,
        total: usize,
    ) -> ScrollArea {
        let area = ScrollArea::vertical()
            .auto_shrink([false, false])
            .min_scrolled_height(height)
            .max_height(height);
        let resized = (height - self.height).abs() > f32::EPSILON;
        if self.restore != Restore::None
            || self.reveal
            || resized
            || (stride - self.stride).abs() > f32::EPSILON
        {
            // egui's kinetic bounds refer to the preceding projection.
            ui.spacing_mut().scroll.kinetic.rubber_band = false;
            let maximum = (points(total, stride) - height).max(0.0);
            let mut offset = points(self.first, stride) + self.offset;
            // Reprojecting a visible row should only move the collection's own viewport.
            if self.reveal || self.restore == Restore::Active || (resized && self.contains(index)) {
                let top = points(index, stride);
                offset = offset.min(top).max(top + stride - height);
            }
            self.restore = Restore::None;
            self.reveal = false;
            return area.vertical_scroll_offset(offset.clamp(0.0, maximum));
        }
        area
    }

    pub(super) fn record(&mut self, offset: f32, height: f32, stride: f32) {
        self.first = lines(offset, stride);
        self.offset = offset - points(self.first, stride);
        self.height = height;
        self.stride = stride;
    }

    pub(super) fn page(&self) -> usize {
        lines(self.height, self.stride).max(1)
    }

    pub(super) fn contains(&self, index: usize) -> bool {
        index >= self.first && points(index - self.first, self.stride) < self.offset + self.height
    }
}

pub(super) fn visible(ui: &mut Ui, window: Rect, stride: f32, count: usize) -> Range<usize> {
    let first = lines(window.top(), stride).min(count);
    let whole = lines(window.bottom(), stride);
    let end = whole.saturating_add(usize::from(points(whole, stride) < window.bottom()));
    ui.set_min_height(points(count, stride));
    ui.add_space(points(first, stride));
    ui.skip_ahead_auto_ids(first);
    // A one-row viewport still needs a neighbouring AccessKit target for forward navigation.
    let minimum = first.saturating_add(2);
    first..end.max(minimum).min(count)
}

#[expect(
    clippy::cast_precision_loss,
    reason = "egui computes virtual row offsets in f32 logical points"
)]
pub(super) fn points(count: usize, stride: f32) -> f32 {
    (count as f32) * stride
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "A virtual viewport floors a non-negative logical offset to a virtual row index"
)]
fn lines(offset: f32, stride: f32) -> usize {
    (offset / stride) as usize
}
