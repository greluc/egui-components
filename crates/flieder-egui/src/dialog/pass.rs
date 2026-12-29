use egui::{Id, Response, Ui};
use flieder_design::metrics;

use super::FormPass;

pub(super) const FORM: &str = "flieder.form";

#[derive(Clone, Copy, Default)]
pub(super) enum Input {
    #[default]
    Idle,
    Submit,
    Blocked,
}

fn update<R>(ui: &Ui, apply: impl FnOnce(&mut FormPass) -> R) -> Option<R> {
    let id = ui
        .stack()
        .iter()
        .find_map(|node| node.tags().get_downcast::<Id>(FORM))?;
    Some(ui.data_mut(|data| apply(data.get_temp_mut_or_default::<FormPass>(*id))))
}

impl FormPass {
    pub(crate) fn register(ui: &Ui, response: &Response, error: Option<&str>) {
        if !response.enabled() {
            return;
        }
        let Some(reveal) = update(ui, |pass| {
            if error.is_some_and(|text| !text.trim().is_empty()) {
                pass.input = Input::Blocked;
            }
            std::mem::take(&mut pass.focus_first)
        }) else {
            return;
        };
        if reveal {
            response.request_focus();
        }
        if !reveal && !response.has_focus() {
            return;
        }
        let target = ui
            .min_rect()
            .expand(f32::from(metrics::FOCUS_GAP + metrics::FOCUS_WIDTH));
        let resized = ui.data_mut(|data| {
            let last = data.get_temp_mut_or_default::<egui::Vec2>(response.id.with("field_size"));
            std::mem::replace(last, target.size()) != target.size()
        });
        if (reveal || response.gained_focus() || resized) && !ui.clip_rect().contains_rect(target) {
            ui.scroll_to_rect(target, None);
        }
    }

    pub(crate) fn submit(ui: &Ui) {
        let _submitted = update(ui, |pass| {
            if matches!(pass.input, Input::Idle) {
                pass.input = Input::Submit;
            }
        });
    }

    pub(crate) fn block(ui: &Ui) {
        let _blocked = update(ui, |pass| pass.input = Input::Blocked);
    }
}
