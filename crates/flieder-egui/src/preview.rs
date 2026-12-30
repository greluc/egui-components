//! Provider-neutral media and viewport interaction.
use crate::{
    Action, ViewTheme,
    inputs::{Change, Scale, Slider},
};
use egui::{Id, Key, Modifiers, Rect, Response, Sense, Ui, accesskit::Role};

/// Formats elapsed whole seconds with an optional hours field.
#[must_use]
pub fn clock(seconds: u64) -> String {
    let minutes = seconds / 60;
    let seconds = seconds % 60;
    if minutes < 60 {
        format!("{minutes:02}:{seconds:02}")
    } else {
        format!("{}:{:02}:{seconds:02}", minutes / 60, minutes % 60)
    }
}
/// An intent for a media or animation host.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Transport {
    /// Toggle playback.
    Play(bool),
    /// Change the repeat mode.
    Repeat(bool),
    /// Preview, accept or revert a position in the host's units.
    Seek(Change<f64>),
    /// Propose a normalised volume.
    Volume(f64),
}
/// A playback bar with optional position and volume tracks.
#[must_use]
pub struct Playback<'a> {
    id: Id,
    play: &'a str,
    repeat: &'a str,
    volume: Option<Volume<'a>>,
}

struct Volume<'a> {
    label: &'a str,
    level: f64,
    format: &'a dyn Fn(f64) -> String,
}
/// Confirmed position with the host's time format and seek limits.
pub struct Timeline<'a> {
    /// Translated name.
    pub name: &'a str,
    /// Valid range and increment.
    pub scale: Scale,
    /// Authoritative position.
    pub position: f64,
    /// Visible time and total for each provisional position.
    pub format: &'a dyn Fn(f64) -> String,
    /// Whether the current source permits seeking.
    pub seekable: bool,
}
impl<'a> Playback<'a> {
    /// Accepts the current play or pause label and a localised loop label.
    pub const fn new(id: Id, play: &'a str, repeat: &'a str) -> Self {
        Self {
            id,
            play,
            repeat,
            volume: None,
        }
    }
    /// Adds a normalised level with the host's localised formatter.
    pub const fn volume(
        mut self,
        label: &'a str,
        level: f64,
        format: &'a dyn Fn(f64) -> String,
    ) -> Self {
        self.volume = Some(Volume {
            label,
            level,
            format,
        });
        self
    }
    /// Omit the timeline for unknown duration.
    #[must_use]
    pub fn show(
        self,
        ui: &mut Ui,
        playing: bool,
        repeating: bool,
        timeline: Option<Timeline<'_>>,
    ) -> Option<Transport> {
        let mut request = None;
        ui.horizontal_wrapped(|ui| {
            if ui
                .add(Action::toolbar(self.id.with("play"), self.play))
                .clicked()
            {
                request = Some(Transport::Play(!playing));
            }
            if ui
                .add(Action::toggle(self.id.with("loop"), self.repeat, repeating))
                .clicked()
            {
                request = Some(Transport::Repeat(!repeating));
            }
        });
        if let Some(track) = timeline {
            let slider = Slider::new(self.id.with("time"), track.name, track.scale).seek_on_press();
            let change = ui
                .add_enabled_ui(track.seekable, |ui| {
                    slider.show_phased(ui, track.position, track.format)
                })
                .inner;
            if let Some(change) = change {
                request = Some(Transport::Seek(change));
            }
        }
        if let Some(volume) = self.volume
            && let Ok(scale) = Scale::try_new(0.0..=1.0, 0.01)
            && let Some(value) = Slider::new(self.id.with("volume"), volume.label, scale).show(
                ui,
                volume.level,
                volume.format,
            )
        {
            request = Some(Transport::Volume(value));
        }
        request
    }
}

/// A focusable preview below a separately allocated tool row.
#[derive(Clone, Copy)]
#[must_use]
pub struct Viewport<'a> {
    id: Id,
    name: &'a str,
    role: Role,
}
/// Geometry and commands for one preview pass.
pub struct View {
    /// Input is confined to this canvas.
    pub response: Response,
    /// Actual drawing bounds after clipping.
    pub visible: Rect,
    /// Occupied tool row.
    pub tools: Rect,
    /// Request the host's default camera or zoom.
    pub reset: bool,
}
impl<'a> Viewport<'a> {
    /// Associates a stable identity and translated name.
    pub const fn new(id: Id, name: &'a str) -> Self {
        Self {
            id,
            name,
            role: Role::Group,
        }
    }

    /// Identifies an interactive drawing surface to assistive technology.
    pub const fn canvas(mut self) -> Self {
        self.role = Role::Canvas;
        self
    }

    /// Reserves controls before accepting canvas input. Home resets the focused view.
    pub fn show(self, ui: &mut Ui, reset: &str, draw: impl FnOnce(&mut Ui)) -> View {
        use flieder_design::metrics;

        let tools = ui.horizontal_wrapped(|ui| {
            let request = ui
                .add(Action::toolbar(self.id.with("reset"), reset))
                .clicked();
            draw(ui);
            request
        });
        let allocated = ui.available_rect_before_wrap();
        let clearance = f32::from(metrics::FOCUS_GAP + metrics::FOCUS_WIDTH);
        let rect = allocated.intersect(ui.clip_rect().shrink(clearance));
        let response = ui.interact(rect, self.id, Sense::click_and_drag());
        if response.clicked() || response.drag_started() {
            response.request_focus();
        }
        let focused = response.has_focus();
        if focused {
            ViewTheme::paint_focus(
                ui,
                &response,
                ViewTheme::controls(ui.stack()).map(|pack| pack.focus),
            );
        }
        ui.ctx().accesskit_node_builder(self.id, |node| {
            node.set_role(self.role);
            node.set_label(self.name);
        });
        let home = response.enabled()
            && focused
            && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Home));
        ui.advance_cursor_after_rect(allocated);
        View {
            response,
            visible: rect.intersect(ui.clip_rect()),
            tools: tools.response.rect,
            reset: tools.inner || home,
        }
    }
}
