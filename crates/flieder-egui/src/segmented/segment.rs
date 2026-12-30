use egui::accesskit::{Action, Role};
use egui::emath::GuiRounding;
use egui::{AsIdSalt, EventFilter, Id, Key, Modifiers, Response, Sense, Ui, UiBuilder, WidgetInfo};

use super::segment_layout::SegmentLayout;
use super::{Preview, PreviewState};
use crate::ViewTheme;

/// How the group measures its options.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Kind {
    /// Equal widths for a set of numbers.
    Numbers,
    /// Content widths for text and optional counts.
    Text,
}

/// One option with a stable host key and localised text.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Segment<'label, Key> {
    key: Key,
    label: &'label str,
    count: Option<&'label str>,
    enabled: bool,
}

impl<'label, Key> Segment<'label, Key> {
    /// Creates an available option.
    pub const fn new(key: Key, label: &'label str) -> Self {
        Self {
            key,
            label,
            count: None,
            enabled: true,
        }
    }

    /// Appends a localised count to the visible and accessible label.
    pub const fn with_count(mut self, count: &'label str) -> Self {
        self.count = Some(count);
        self
    }

    /// Leaves the choice visible and excludes it from activation and keyboard navigation.
    pub const fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }

    pub(super) fn caption(&self) -> String {
        self.count.map_or_else(
            || self.label.to_owned(),
            |count| format!("{} ({count})", self.label),
        )
    }
}

/// Draws a radio group and returns the newly chosen key once on activation.
/// Supply a viewport-unique group ID and distinct stable keys for its options.
#[must_use]
pub fn show<K: Copy + Eq + AsIdSalt>(
    ui: &mut Ui,
    id: Id,
    label: &str,
    kind: Kind,
    selected: K,
    options: &[Segment<'_, K>],
) -> Option<K> {
    draw(ui, id, label, kind, selected, options, None)
}

/// Paints a labelled sample with no activation, keyboard stop or focus request.
/// Supply distinct group IDs and stable keys as for [`show`].
pub fn preview<K: Copy + Eq + AsIdSalt>(
    ui: &mut Ui,
    id: Id,
    label: &str,
    kind: Kind,
    sample: Preview<K>,
    options: &[Segment<'_, K>],
) {
    let _change = draw(
        ui,
        id,
        label,
        kind,
        sample.selected,
        options,
        Some((sample.target, sample.state)),
    );
}

fn draw<K: Copy + Eq + AsIdSalt>(
    ui: &mut Ui,
    id: Id,
    label: &str,
    kind: Kind,
    selected: K,
    options: &[Segment<'_, K>],
    sample: Option<(K, PreviewState)>,
) -> Option<K> {
    if options.is_empty() {
        return None;
    }
    let group = UiBuilder::new()
        .scope_id(id)
        .accessibility_role(Role::RadioGroup)
        .accessibility_label(label);
    ui.scope_builder(group, |ui| {
        let focus = if sample.is_none() {
            tab_stop(ui, id, selected, options)
        } else {
            None
        };
        let layout = SegmentLayout::allocate(ui, kind, options);
        let mut change = None;
        let mut ring = None;
        for (index, (option, cell)) in options.iter().zip(&layout.cells).enumerate() {
            let item = id.with(option.key);
            let available = option.enabled && ui.is_enabled();
            let state = sample.map(|(target, state)| {
                if !available {
                    PreviewState::Disabled
                } else if target == option.key {
                    state
                } else {
                    PreviewState::Rest
                }
            });
            let enabled = available && state.is_none();
            let sense = if !enabled {
                Sense::hover()
            } else if Some(item) == focus {
                Sense::click()
            } else {
                Sense::CLICK
            };
            let response = ui.interact(cell.target, item, sense);
            let checked = option.key == selected;
            describe(
                ui,
                &response,
                cell.text.text(),
                enabled,
                checked,
                index,
                options.len(),
            );
            if enabled && response.clicked() {
                response.request_focus();
                if !checked {
                    change = Some(option.key);
                }
            }
            cell.paint(ui, available, checked, &response, state);
            if state.map_or_else(|| response.has_focus(), |s| s == PreviewState::Focused) {
                ring = Some(response);
            }
        }
        layout.borders(ui);
        if let Some(response) = ring {
            show_focus(ui, &response, sample.is_some());
        }
        change
    })
    .inner
}

fn show_focus(ui: &Ui, response: &Response, preview: bool) {
    let clip = ui.clip_rect();
    if preview || clip.contains_rect(ViewTheme::focus_rect(response)) {
        ViewTheme::paint_focus(
            ui,
            response,
            ViewTheme::controls(ui.stack()).map(|pack| pack.focus),
        );
        return;
    }

    ViewTheme::focus_inside(ui, response);
    // ScrollArea snaps content to physical pixels but keeps a fractional clip.
    let scale = ui.pixels_per_point();
    let visible = clip.round_to_pixels(scale);
    let target = response.rect.round_to_pixels(scale);
    if !visible.contains_rect(target)
        && (response.gained_focus() || target.height() <= visible.height())
    {
        response.scroll_to_me(None);
    }
}

fn describe(
    ui: &Ui,
    response: &Response,
    label: &str,
    enabled: bool,
    checked: bool,
    index: usize,
    total: usize,
) {
    response.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, checked, label));
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_size_of_set(total);
        node.set_position_in_set(index + 1);
        node.set_selected(checked);
        if enabled {
            node.add_action(Action::Focus);
        }
    });
}

fn tab_stop<K: Copy + Eq + AsIdSalt>(
    ui: &Ui,
    id: Id,
    selected: K,
    options: &[Segment<'_, K>],
) -> Option<Id> {
    let focused = ui.memory(egui::Memory::focused);
    let active = options
        .iter()
        .position(|option| option.enabled && Some(id.with(option.key)) == focused);
    let Some(index) = active else {
        return options
            .iter()
            .find(|item| item.enabled && item.key == selected)
            .or_else(|| options.iter().find(|item| item.enabled))
            .map(|item| id.with(item.key));
    };
    let current = focused?;
    ui.memory_mut(|memory| {
        memory.set_focus_lock_filter(
            current,
            EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                ..EventFilter::default()
            },
        );
    });
    let forward = ui.input_mut(|input| {
        if input.consume_key(Modifiers::NONE, Key::ArrowRight)
            || input.consume_key(Modifiers::NONE, Key::ArrowDown)
        {
            Some(true)
        } else if input.consume_key(Modifiers::NONE, Key::ArrowLeft)
            || input.consume_key(Modifiers::NONE, Key::ArrowUp)
        {
            Some(false)
        } else {
            None
        }
    });
    let next = match forward {
        Some(true) => options
            .iter()
            .cycle()
            .skip(index + 1)
            .take(options.len())
            .find(|item| item.enabled),
        Some(false) => options
            .iter()
            .rev()
            .cycle()
            .skip(options.len() - index)
            .take(options.len())
            .find(|item| item.enabled),
        None => return focused,
    }?;
    let item = id.with(next.key);
    ui.memory_mut(|memory| memory.request_focus(item));
    Some(item)
}
