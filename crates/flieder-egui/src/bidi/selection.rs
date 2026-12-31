use std::ops::Range;
use std::sync::Arc;

use egui::accesskit::Role;
use egui::text_selection::{CCursorRange, visuals};
use egui::{
    CursorIcon, Event, Galley, Id, Key, Label, Memory, Modifiers, PointerButton, Pos2, Response,
    Sense, Ui, WidgetInfo,
};

use super::cluster::Cluster;
use super::line;

#[derive(Clone, Copy)]
struct Selection {
    owner: Id,
    frame: u64,
    anchor: usize,
    head: usize,
    // Keep the pointer's run direction across keyboard steps, even at a run boundary.
    rtl: bool,
}

impl Selection {
    fn range(self) -> Range<usize> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }

    fn keyboard(&mut self, ui: &Ui, text: &str, clusters: &[Cluster]) {
        use unicode_segmentation::UnicodeSegmentation as _;

        ui.input_mut(|input| {
            if input.consume_key(Modifiers::COMMAND, Key::A) {
                self.anchor = 0;
                self.head = text.len();
                // Select All places the moving end at the last visible logical grapheme.
                self.rtl = clusters
                    .iter()
                    .filter(|cluster| cluster.rect.is_positive())
                    .max_by_key(|cluster| cluster.bytes.end)
                    .is_some_and(|cluster| cluster.rtl);
                return;
            }
            let left = input.consume_key(Modifiers::SHIFT, Key::ArrowLeft);
            if !left && !input.consume_key(Modifiers::SHIFT, Key::ArrowRight) {
                return;
            }
            if left == self.rtl {
                if let Some(next) = text.get(self.head..).and_then(|s| s.graphemes(true).next()) {
                    self.head += next.len();
                }
            } else if let Some(previous) = text
                .get(..self.head)
                .and_then(|s| s.graphemes(true).next_back())
            {
                self.head -= previous.len();
            }
        });
    }
}

fn hit(clusters: &[Cluster], point: Pos2) -> Option<&Cluster> {
    let distance = |cluster: &Cluster| {
        let closest = cluster.rect.clamp(point);
        ((closest.y - point.y).abs(), (closest.x - point.x).abs())
    };
    clusters
        .iter()
        .filter(|cluster| cluster.rect.is_positive())
        .min_by(|a, b| {
            let (ay, ax) = distance(a);
            let (by, bx) = distance(b);
            ay.total_cmp(&by).then_with(|| ax.total_cmp(&bx))
        })
}

fn pointer(
    response: &Response,
    text: &str,
    clusters: &[Cluster],
    point: Pos2,
    previous: Option<Selection>,
) -> Option<Selection> {
    use unicode_segmentation::UnicodeSegmentation as _;

    let cluster = hit(clusters, point)?;
    let head = if (point.x < cluster.rect.center().x) == cluster.rtl {
        cluster.bytes.end
    } else {
        cluster.bytes.start
    };
    let mut selected = Selection {
        owner: response.id.with(text),
        frame: response.ctx.cumulative_frame_nr(),
        anchor: head,
        head,
        rtl: cluster.rtl,
    };
    if response.double_clicked() {
        let (index, word) = text
            .split_word_bound_indices()
            .find(|(start, word)| (*start..*start + word.len()).contains(&cluster.bytes.start))?;
        let tail = word.trim_start_matches(line::directional_control);
        selected.anchor = index + (word.len() - tail.len());
        selected.head = selected.anchor + tail.trim_end_matches(line::directional_control).len();
    } else if let Some(range) = previous
        && !response.clicked()
    {
        selected.anchor = range.anchor;
    }
    Some(selected)
}

fn update(
    ui: &Ui,
    response: &Response,
    text: &str,
    clusters: &[Cluster],
    origin: Pos2,
) -> Option<Range<usize>> {
    let key = ui.ctx().viewport_id().0.with("notice-selection");
    let frame = ui.ctx().cumulative_frame_nr();
    let mut active = ui
        .data(|data| data.get_temp::<Selection>(key))
        .filter(|selection| {
            selection.owner == response.id.with(text) && frame.saturating_sub(selection.frame) <= 1
        });
    let primary = PointerButton::Primary;
    if ui.input(|input| input.pointer.primary_pressed() || input.key_pressed(Key::Escape)) {
        active = None;
    }
    let pressing =
        response.is_pointer_button_down_on() && ui.input(|input| input.pointer.primary_down());
    if (pressing || response.clicked_by(primary) || response.drag_stopped_by(primary))
        && let Some(position) = response.interact_pointer_pos()
    {
        if (response.drag_started_by(primary)
            || response.double_clicked()
            || pressing && active.is_none())
            && let Some(id) = ui.memory(Memory::focused)
        {
            ui.memory_mut(|memory| memory.surrender_focus(id));
        }
        active = pointer(
            response,
            text,
            clusters,
            position - origin.to_vec2(),
            active,
        );
    }
    let mut selected = active?;
    if ui.memory(|memory| {
        memory.focused().is_some_and(|id| id != response.id)
            || !memory.allows_interaction(response.layer_id)
    }) {
        return None;
    }
    selected.frame = frame;
    selected.keyboard(ui, text, clusters);
    ui.data_mut(|data| data.insert_temp(key, selected));
    let range = selected.range();
    if !range.is_empty()
        && ui.input(|input| input.events.contains(&Event::Copy))
        && let Some(value) = text.get(range.clone())
    {
        ui.copy_text(value.to_owned());
    }
    Some(range)
}

fn highlight(ui: &Ui, galley: &mut Arc<Galley>, clusters: &[Cluster], range: &Range<usize>) {
    let selected =
        |cluster: &Cluster| cluster.rect.is_positive() && range.contains(&cluster.bytes.start);
    // A logical range can cover disjoint visual spans on the same line.
    let spans = clusters
        .chunk_by(|a, b| a.rect.y_range() == b.rect.y_range() && selected(a) == selected(b));
    for span in spans {
        if let Some(first) = span.first().filter(|item| selected(item))
            && let Some(last) = span.last()
        {
            let from = galley.cursor_from_pos(first.rect.left_center().to_vec2());
            let to = galley.cursor_from_pos(last.rect.right_center().to_vec2());
            visuals::paint_text_selection(galley, ui.visuals(), &CCursorRange::two(from, to), None);
        }
    }
}

pub(super) fn show(ui: &mut Ui, galley: Arc<Galley>, clusters: &[Cluster]) -> Response {
    let (position, mut galley, mut response) =
        Label::new(galley).sense(Sense::hover()).layout_in_ui(ui);
    response.widget_info(|| WidgetInfo::labeled(Role::Label, ui.is_enabled(), galley.text()));
    if ui.style().interaction.selectable_labels && response.enabled() {
        response = response.on_hover_cursor(CursorIcon::Text);
        let origin = position + galley.rect.min.to_vec2();
        if let Some(range) = update(ui, &response, galley.text(), clusters, origin) {
            highlight(ui, &mut galley, clusters, &range);
        }
    }
    ui.painter()
        .galley(position, galley, ui.visuals().text_color());
    response
}
