use egui::{Id, Rect, ScrollArea, Ui, UiBuilder, vec2};

/// A virtual list backed by non-decreasing row offsets in points.
#[must_use]
pub struct Report<F> {
    id: Id,
    count: usize,
    offset: F,
}
impl<F: Fn(usize) -> f32> Report<F> {
    /// The offset at zero is zero and the offset at count is the full height.
    /// Include gaps and remeasure for the current width before calling.
    pub const fn new(id: Id, count: usize, offset: F) -> Self {
        Self { id, count, offset }
    }

    fn first(&self, y: f32) -> usize {
        let mut low = 0;
        let mut high = self.count;
        while low < high {
            let mid = low + (high - low) / 2;
            if (self.offset)(mid + 1) <= y {
                low = mid + 1;
            } else {
                high = mid;
            }
        }
        low
    }
    /// Draws only visible rows. Supply a jump once when navigation is requested.
    pub fn show(&self, ui: &mut Ui, jump: Option<usize>, mut row: impl FnMut(&mut Ui, usize)) {
        let mut scroll = ScrollArea::vertical().id_salt(self.id);
        if let Some(target) = jump.filter(|&target| target < self.count) {
            scroll = scroll.vertical_scroll_offset((self.offset)(target));
        }
        scroll.show_viewport(ui, |ui, viewport| {
            ui.set_min_height((self.offset)(self.count));
            let origin = ui.min_rect().min;
            for index in self.first(viewport.top())..self.count {
                let y = (self.offset)(index);
                if y >= viewport.bottom() {
                    break;
                }
                let height = (self.offset)(index + 1) - y;
                if height <= 0.0 {
                    continue;
                }
                let rect =
                    Rect::from_min_size(origin + vec2(0.0, y), vec2(ui.available_width(), height));
                let mut child = ui.new_child(
                    UiBuilder::new()
                        .scope_id(self.id.with(index))
                        .max_rect(rect),
                );
                child.shrink_clip_rect(rect);
                row(&mut child, index);
            }
        });
    }
}
