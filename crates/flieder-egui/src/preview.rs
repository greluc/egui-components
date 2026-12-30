//! Provider-neutral media and viewport interaction.
use crate::inputs::{Change, InvalidScale, Scale, Slider};
use crate::{Action, ViewTheme};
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
    volume_scale: Scale,
}

/// Host command and the actual focus targets for the tracks present in this frame.
#[non_exhaustive]
#[must_use]
pub struct PlaybackResponse {
    /// Command proposed to the host.
    pub request: Option<Transport>,
    /// Seek track, absent when the duration is unknown.
    pub timeline: Option<Response>,
    /// Level control when volume is available.
    pub volume: Option<Response>,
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
            volume_scale: Scale::UNIT,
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
    /// Configures the normalised level's pointer, arrow and page distances.
    ///
    /// # Errors
    /// Returns an error for invalid distances on the unit interval.
    pub fn try_volume_steps(
        mut self,
        drag: f64,
        step: f64,
        page: f64,
    ) -> Result<Self, InvalidScale> {
        self.volume_scale = Scale::try_with_steps(0.0..=1.0, drag, step, page)?;
        Ok(self)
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
        self.show_with_response(ui, playing, repeating, timeline)
            .request
    }

    /// Returns the track responses alongside the command and cancels an obsolete seek.
    pub fn show_with_response(
        self,
        ui: &mut Ui,
        playing: bool,
        repeating: bool,
        timeline: Option<Timeline<'_>>,
    ) -> PlaybackResponse {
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
        let time_id = self.id.with("time");
        let timeline = if let Some(track) = timeline {
            let slider = Slider::new(time_id, track.name, track.scale).seek_on_press();
            let output = ui
                .add_enabled_ui(track.seekable, |ui| {
                    slider.show_phased_with_response(ui, track.position, track.format)
                })
                .inner;
            if let Some(change) = output.inner {
                request = Some(Transport::Seek(change));
            }
            Some(output.response)
        } else {
            if Slider::cancel(ui, time_id) {
                request = Some(Transport::Seek(Change::Revert));
            }
            None
        };
        let volume = self.volume.map(|volume| {
            let slider = Slider::new(self.id.with("volume"), volume.label, self.volume_scale);
            let output = slider.show_with_response(ui, volume.level, volume.format);
            if let Some(value) = output.inner {
                request = Some(Transport::Volume(value));
            }
            output.response
        });
        PlaybackResponse {
            request,
            timeline,
            volume,
        }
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
