use egui::accesskit::Role;
use egui::{AsIdSalt, Frame, Id, Response, ScrollArea, TextStyle, Ui, UiBuilder, UiStackInfo};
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

/// Shows a form with a safe default and a footer that scrolls when space is tight.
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
        let footer = Footer {
            anchor: opener.id,
            choices,
            active,
            destructive,
        };
        let available = height - footer.height(ui) - ui.spacing().item_spacing.y;
        let field = ControlLayout::new(ui, ControlRole::Search).minimum.y
            + ui.text_style_height(&TextStyle::Body)
            + ui.spacing().item_spacing.y
            + f32::from(2 * sheet::CONTENT_MARGIN);
        let mut scroll = ScrollArea::vertical()
            .min_scrolled_height(1.0)
            .auto_shrink([false, true])
            .animated(false);
        if !active {
            scroll = scroll.vertical_scroll_offset(0.0);
        }
        let content = |ui: &mut Ui| {
            let info = UiStackInfo::default().with_tag_value(FORM, id);
            ui.heading(title);
            ui.scope_builder(UiBuilder::new().ui_stack_info(info), draw_and_validate)
                .inner
        };
        let frame = Frame::new().inner_margin(sheet::CONTENT_MARGIN);
        if available < field {
            scroll
                .max_height(height)
                .show(ui, |ui| {
                    frame
                        .show(ui, |ui| {
                            let valid = content(ui);
                            footer.show(ui, valid, Placement::Scrolling)
                        })
                        .inner
                })
                .inner
        } else {
            let valid = scroll
                .max_height(available)
                .show(ui, |ui| frame.show(ui, content).inner)
                .inner;
            footer.show(ui, valid, Placement::Fixed)
        }
    })
}

#[derive(Clone, Copy)]
enum Placement {
    Scrolling,
    Fixed,
}

struct Footer<'form, K> {
    anchor: Id,
    choices: &'form [Choice<'form, K>],
    active: bool,
    destructive: bool,
}

impl<K: Copy + AsIdSalt> Footer<'_, K> {
    fn show(&self, ui: &mut Ui, valid: bool, placement: Placement) -> Option<K> {
        let pass = ui
            .data_mut(|data| data.remove_temp::<FormPass>(self.anchor.with(FORM)))
            .unwrap_or_default();
        let enabled = valid && !matches!(pass.input, Input::Blocked);
        let default = self.choices.iter().position(|choice| {
            enabled && !self.destructive && matches!(choice.kind, Kind::Primary(_))
        });
        ui.horizontal_wrapped(|ui| {
            let mut picked = None;
            for (index, choice) in self.choices.iter().enumerate() {
                let cancel = matches!(choice.kind, Kind::Cancel);
                let action = choice.action(self.anchor.with(choice.key));
                let button = ui.add_enabled(enabled || cancel, action);
                let primary = Some(index) == default;
                if primary {
                    ui.ctx().accesskit_node_builder(button.id, |node| {
                        node.set_role(Role::DefaultButton);
                    });
                }
                let initial = !self.active && (pass.focus_first || self.destructive) && cancel;
                if matches!(placement, Placement::Scrolling) {
                    sheet::reveal(ui, &button, initial);
                } else if initial {
                    button.request_focus();
                }
                if self.active
                    && (button.clicked() || (primary && matches!(pass.input, Input::Submit)))
                {
                    picked = Some(choice.key);
                }
            }
            picked
        })
        .inner
    }

    fn height(&self, ui: &Ui) -> f32 {
        let gap = ui.spacing().item_spacing;
        let width = ui.available_width();
        let mut height = 0.0;
        let mut row = 0.0_f32;
        let mut used = 0.0;
        for choice in self.choices {
            let target = choice.action(self.anchor.with(choice.key)).size(ui, width);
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
}
