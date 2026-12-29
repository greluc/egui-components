use std::time::Duration;

use egui::accesskit::Role;
use egui::{
    Align2, EventFilter, Id, InnerResponse, Key, KeyboardShortcut, Margin, Modifiers, Response,
    TextBuffer, TextEdit, Ui,
};
use flieder_design::ControlRole;

use crate::{Action, ControlLayout, Field, status};

/// A change to the host's filter or a request to move focus.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum SearchEvent {
    /// Apply the updated query immediately.
    Changed,
    /// Move to the first result.
    EnterResults,
    /// The empty editor relinquished focus.
    Left,
}

fn editor<'input>(ui: &Ui, query: &'input mut dyn TextBuffer) -> TextEdit<'input> {
    let layout = ControlLayout::new(ui, ControlRole::Search);
    TextEdit::singleline(query)
        .font(layout.font)
        .min_size(layout.minimum)
        .align(Align2::LEFT_CENTER)
}

impl<'copy, 'input> Field<'copy, TextEdit<'input>> {
    /// Builds a single-line search input with the current density and a permanent label.
    pub fn search(ui: &Ui, id: Id, label: &'copy str, query: &'input mut dyn TextBuffer) -> Self {
        Self::new(id, label, editor(ui, query))
    }
}

impl Field<'_, TextEdit<'_>> {
    /// Shows a search input with a named clear button and a polite result count.
    /// Pass the translated count for the current query on every frame.
    #[must_use]
    pub fn search_with_results(
        ui: &mut Ui,
        id: Id,
        label: &str,
        query: &mut String,
        clear: &str,
        results: &str,
    ) -> Option<SearchEvent> {
        Self::search_response(ui, id, label, query, clear, results).inner
    }

    /// Returns the search editor for host-managed scrolling alongside the search event.
    #[must_use]
    pub fn search_response(
        ui: &mut Ui,
        id: Id,
        label: &str,
        query: &mut String,
        clear: &str,
        results: &str,
    ) -> InnerResponse<Option<SearchEvent>> {
        let input_id = id.with("editor");
        let focused = ui.is_enabled()
            && ui.input(|input| input.focused)
            && ui.memory(|mem| mem.has_focus(input_id) && mem.allows_interaction(ui.layer_id()));
        let cancel = focused && Action::take_cancel(ui);
        let down = focused
            && Action::take_shortcut(ui, KeyboardShortcut::new(Modifiers::NONE, Key::ArrowDown));
        let control = editor(ui, query)
            .margin(Margin {
                left: LENS_SPACE,
                ..Margin::symmetric(4, 2)
            })
            .id(input_id)
            .event_filter(EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                tab: false,
                escape: true,
            });
        let response = ui.add(Field::new(id, label, control).native_frame(true));
        paint_lens(ui, &response);
        ui.ctx()
            .accesskit_node_builder(input_id, |node| node.set_role(Role::SearchInput));
        let clicked = !query.is_empty() && ui.add(Action::new(id.with("clear"), clear)).clicked();
        let event = if cancel && query.is_empty() {
            response.surrender_focus();
            Some(SearchEvent::Left)
        } else if cancel || clicked {
            query.clear();
            response.request_focus();
            Some(SearchEvent::Changed)
        } else if response.changed() {
            Some(SearchEvent::Changed)
        } else {
            down.then_some(SearchEvent::EnterResults)
        };
        announce(
            ui,
            id.with("count"),
            results,
            event == Some(SearchEvent::Changed),
        );
        InnerResponse {
            inner: event,
            response,
        }
    }
}

const LENS_SPACE: i8 = 24;

fn paint_lens(ui: &Ui, response: &Response) {
    let centre = response.rect.left_center() + egui::vec2(f32::from(LENS_SPACE) * 0.5, -1.0);
    let radius = f32::from(LENS_SPACE) * 0.2;
    let stroke = ui.visuals().widgets.inactive.fg_stroke;
    ui.painter().circle_stroke(centre, radius, stroke);
    let diagonal = egui::Vec2::splat(radius * std::f32::consts::FRAC_1_SQRT_2);
    ui.painter()
        .line_segment([centre + diagonal, centre + diagonal * 2.0], stroke);
}

#[derive(Clone, Default)]
struct Summary {
    text: String,
    deadline: f64,
}

fn announce(ui: &mut Ui, id: Id, results: &str, changed: bool) {
    const PAUSE: Duration = Duration::from_millis(500);
    let time = ui.input(|input| input.time);
    let mut summary = ui
        .data_mut(|data| data.remove_temp::<Summary>(id))
        .unwrap_or_else(|| Summary {
            text: results.to_owned(),
            deadline: time,
        });
    if changed {
        summary.deadline = time + PAUSE.as_secs_f64();
        ui.ctx().request_repaint();
    }
    if summary.deadline > time {
        ui.ctx()
            .request_repaint_after(Duration::from_secs_f64(summary.deadline - time));
    } else if summary.text != results {
        results.clone_into(&mut summary.text);
    }
    status::show(ui, id, &summary.text);
    ui.data_mut(|data| data.insert_temp(id, summary));
}
