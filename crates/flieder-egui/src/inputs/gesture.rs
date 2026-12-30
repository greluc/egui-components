use egui::{Event, Id, InputState, Key, PointerButton, Pos2, Rect, Response, TouchPhase, Ui, Vec2};

use super::Change;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TrackPress {
    Page,
    Seek,
}

#[derive(Clone, Copy)]
struct Drag<T> {
    pass: u64,
    start: T,
    last: Pos2,
    dragging: bool,
    previewed: bool,
    grab: Option<Vec2>,
    draft: T,
}

fn previous<T: Copy + 'static>(ui: &Ui, id: Id) -> Option<Drag<T>> {
    let pass = ui.ctx().cumulative_pass_nr();
    ui.data(|data| data.get_temp::<Drag<T>>(id))
        .filter(|drag| drag.pass + 1 == pass)
}

pub(super) fn captured<T: Copy + 'static>(ui: &Ui, id: Id) -> bool {
    let pass = ui.ctx().cumulative_pass_nr();
    ui.data(|data| data.get_temp::<Drag<T>>(id))
        .is_some_and(|drag| drag.pass == pass)
}

pub(super) fn draft<T: Copy + 'static>(ui: &Ui, id: Id) -> Option<T> {
    previous::<T>(ui, id).map(|state| state.draft)
}

pub(super) fn cancel(ui: &Ui, id: Id) -> bool {
    if previous::<f64>(ui, id).is_none() {
        return false;
    }
    ui.data_mut(|data| data.remove::<Drag<f64>>(id));
    true
}

#[derive(Default)]
struct Pointer {
    press: Option<Pos2>,
    sample: Option<Pos2>,
    released: bool,
}

impl Pointer {
    fn read(input: &InputState, continuing: bool) -> Option<Self> {
        if !input.focused || input.key_pressed(Key::Escape) || input.multi_touch().is_some() {
            return None;
        }
        let mut pointer = Self::default();
        let mut touching = continuing;
        for event in &input.events {
            if matches!(
                event,
                Event::WindowFocused(false)
                    | Event::Touch {
                        phase: TouchPhase::Cancel,
                        ..
                    }
            ) {
                return None;
            }
            if pointer.released {
                continue;
            }
            if matches!(event, Event::PointerGone) {
                return None;
            }
            if matches!(
                event,
                Event::Touch {
                    phase: TouchPhase::Start,
                    ..
                }
            ) {
                if touching {
                    return None;
                }
                touching = true;
            }
            if let Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                ..
            } = *event
            {
                if pressed {
                    if continuing || pointer.press.is_some() {
                        return None;
                    }
                    pointer.press = Some(pos);
                } else {
                    pointer.released = true;
                    pointer.sample = Some(pos);
                }
            } else if let Event::PointerMoved(pos) = *event
                && (continuing || pointer.press.is_some())
            {
                pointer.sample = Some(pos);
            }
        }
        if pointer.sample.is_some_and(|point| !point.is_finite())
            || (!pointer.released && !input.pointer.primary_down())
        {
            return None;
        }
        Some(pointer)
    }
}

pub(super) fn drag<T: Copy + Send + Sync + PartialEq + 'static>(
    ui: &Ui,
    response: &Response,
    confirmed: T,
    hit: Rect,
    project: impl Fn(Vec2, Pos2) -> T,
    track_click: impl FnOnce(Pos2) -> T,
    track: TrackPress,
) -> Option<Change<T>> {
    let id = response.id;
    let active = previous::<T>(ui, id);
    if active.is_none() && !ui.input(|input| input.pointer.primary_pressed()) {
        return None;
    }
    let pointer = ui.input(|input| Pointer::read(input, active.is_some()));
    let Some(pointer) = pointer.filter(|pointer| {
        response.enabled()
            && (pointer.released || response.is_pointer_button_down_on())
            && active.is_none_or(|state| {
                !state.dragging || response.dragged() || response.drag_stopped()
            })
            && !ui.ctx().dragging_something_else(id)
            && active.is_none_or(|state| state.start == confirmed || state.draft == confirmed)
    }) else {
        ui.data_mut(|data| data.remove::<Drag<T>>(id));
        return active.map(|_| Change::Revert);
    };
    let local = ui
        .ctx()
        .layer_transform_from_global(response.layer_id)
        .unwrap_or_default();
    let pass = ui.ctx().cumulative_pass_nr();
    let mut state = if let Some(state) = active {
        state
    } else {
        let press = pointer.press?;
        let point = local * press;
        // A press and release in one pass never set egui's drag flag.
        let owns_press = response.is_pointer_button_down_on()
            || (pointer.released && ui.ctx().layer_id_at(press) == Some(response.layer_id));
        if !owns_press || !response.interact_rect.contains(point) {
            return None;
        }
        // On the shortest seek track the thumb edge coincides with the midpoint.
        let grabbed = match track {
            TrackPress::Page => hit.contains(point),
            TrackPress::Seek => hit.signed_distance_to_pos(point) < 0.0,
        };
        let mut state = Drag {
            pass,
            start: confirmed,
            last: point,
            dragging: false,
            previewed: false,
            grab: grabbed.then_some(point - hit.min),
            draft: confirmed,
        };
        if state.grab.is_none() && track == TrackPress::Seek {
            let centre = hit.size() * 0.5;
            state.grab = Some(centre);
            state.draft = project(centre, point);
            response.request_focus();
        }
        state
    };
    state.pass = pass;
    state.dragging = response.dragged();
    let previous = active.map_or(confirmed, |state| state.draft);
    if let Some(sample) = pointer.sample {
        let point = local * sample;
        if let Some(grab) = state.grab {
            if point != state.last {
                state.draft = project(grab, point);
                state.last = point;
            }
        } else if pointer.released && response.clicked_by(PointerButton::Primary) {
            state.draft = track_click(point);
            response.request_focus();
        }
    }
    let value = state.draft;
    let changed = value != previous;
    if pointer.released {
        ui.data_mut(|data| data.remove::<Drag<T>>(id));
        if value == confirmed {
            state.previewed.then_some(Change::Revert)
        } else {
            ui.ctx().request_repaint();
            Some(Change::Commit { value, changed })
        }
    } else {
        state.previewed |= changed;
        ui.data_mut(|data| data.insert_temp(id, state));
        changed.then_some(Change::Preview(value))
    }
}
