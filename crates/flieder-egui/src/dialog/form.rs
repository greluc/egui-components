use egui::accesskit::Role;
use egui::{AsIdSalt, Frame, Id, Response, ScrollArea, Ui, UiBuilder, UiStackInfo};
use flieder_design::ControlRole;

use super::decision::Kind;
use super::pass::{FORM, Input};
use super::{Choice, FormPass, Outcome, sheet};
use crate::ControlLayout;

/// A stable form identity and the focus target to restore on closing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FormAnchor {
    pub(super) id: Id,
    pub(super) return_focus: Id,
}

impl FormAnchor {
    /// Associates the form with a persistent target in the parent window.
    #[must_use]
    pub const fn new(id: Id, return_focus: Id) -> Self {
        Self { id, return_focus }
    }
}

impl From<&Response> for FormAnchor {
    fn from(response: &Response) -> Self {
        Self::new(response.id, response.id)
    }
}

/// Shows a scrollable form with a separate action area and a safe default.
///
/// Return whether submission is valid after handling field events. Include a cancel
/// action, use distinct choice keys and keep calling when closed to restore focus.
#[must_use]
pub fn form<K: Copy + AsIdSalt>(
    parent: &Ui,
    opener: &Response,
    open: bool,
    title: &str,
    choices: &[Choice<'_, K>],
    draw_and_validate: impl FnOnce(&mut Ui) -> bool,
) -> Outcome<K> {
    form_at(
        parent,
        opener.into(),
        open,
        title,
        choices,
        draw_and_validate,
    )
}

/// Shows a form launched by a transient menu item or shortcut.
/// Keep calling with the same anchor when closed to restore focus.
#[must_use]
pub fn form_at<K: Copy + AsIdSalt>(
    parent: &Ui,
    opener: FormAnchor,
    open: bool,
    title: &str,
    choices: &[Choice<'_, K>],
    draw_and_validate: impl FnOnce(&mut Ui) -> bool,
) -> Outcome<K> {
    let destructive = choices
        .iter()
        .any(|choice| matches!(choice.kind, Kind::Destructive));
    let kind = if destructive {
        sheet::Kind::DestructiveForm
    } else {
        sheet::Kind::Form
    };
    sheet::show(parent, opener, open, title, kind, |ui, active, height| {
        let id = opener.id.with(FORM);
        let active = active
            && !ui
                .data_mut(|data| data.remove_temp::<bool>(id))
                .unwrap_or_default();
        if ui.is_sizing_pass() {
            ui.data_mut(|data| data.insert_temp(id, true));
        }
        let pass = FormPass {
            focus_first: !active && !destructive,
            ..FormPass::default()
        };
        ui.data_mut(|data| data.insert_temp(id, pass));
        let available = height - footer_height(ui, choices) - ui.spacing().item_spacing.y;
        let mut scroll = ScrollArea::vertical()
            .min_scrolled_height(1.0)
            .max_height(available.max(1.0))
            .auto_shrink([false, true])
            .animated(false);
        if !active {
            scroll = scroll.vertical_scroll_offset(0.0);
        }
        let valid = scroll
            .show(ui, |ui| {
                let info = UiStackInfo::default().with_tag_value(FORM, id);
                Frame::new()
                    .inner_margin(sheet::CONTENT_MARGIN)
                    .show(ui, |ui| {
                        ui.heading(title);
                        ui.scope_builder(UiBuilder::new().ui_stack_info(info), draw_and_validate)
                            .inner
                    })
                    .inner
            })
            .inner;
        let pass = ui
            .data_mut(|data| data.remove_temp::<FormPass>(id))
            .unwrap_or_default();
        let enabled = valid && !matches!(pass.input, Input::Blocked);
        let default = choices
            .iter()
            .position(|choice| enabled && !destructive && matches!(choice.kind, Kind::Primary(_)));
        ui.horizontal_wrapped(|ui| {
            let mut picked = None;
            for (index, choice) in choices.iter().enumerate() {
                let cancel = matches!(choice.kind, Kind::Cancel);
                let action = choice.action(opener.id.with(choice.key));
                let button = ui.add_enabled(enabled || cancel, action);
                let primary = Some(index) == default;
                if primary {
                    ui.ctx().accesskit_node_builder(button.id, |node| {
                        node.set_role(Role::DefaultButton);
                    });
                }
                if !active && (pass.focus_first || destructive) && cancel {
                    button.request_focus();
                }
                if active && (button.clicked() || (primary && matches!(pass.input, Input::Submit)))
                {
                    picked = Some(choice.key);
                }
            }
            picked
        })
        .inner
    })
}

fn footer_height<K>(ui: &Ui, choices: &[Choice<'_, K>]) -> f32 {
    let layout = ControlLayout::new(ui, ControlRole::Action);
    let gap = ui.spacing().item_spacing;
    let width = ui.available_width();
    let mut height = 0.0;
    let mut row = 0.0_f32;
    let mut used = 0.0;
    for choice in choices {
        let target = sheet::action_size(ui, &layout, choice.label);
        if used > 0.0 && used + target.x > width {
            height += row + gap.y;
            used = 0.0;
            row = 0.0;
        }
        used += target.x + gap.x;
        row = row.max(target.y);
    }
    height + row
}
