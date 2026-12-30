use egui::{Align, Color32, Id, Layout, Stroke, StrokeKind, Ui};
use flieder_egui::design::ControlRole;
use flieder_egui::{ControlLayout, protected_surface, typography};

use crate::gallery::Gallery;

const EMERGENCY: Color32 = Color32::from_rgb(218, 26, 50);

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Command {
    Emergency,
    PowerOff,
    LocoStop,
}

const fn captions(app: &Gallery) -> [(Command, &'static str, &'static str); 3] {
    [
        (
            Command::Emergency,
            app.text("Not-Halt", "Emergency stop"),
            app.text("Halt", "Stop"),
        ),
        (
            Command::PowerOff,
            app.text("Strom aus", "Power off"),
            app.text("Aus", "Off"),
        ),
        (
            Command::LocoStop,
            app.text("Lokstopp", "Loco stop"),
            app.text("Lok", "Cab"),
        ),
    ]
}

pub(super) fn show(ui: &mut Ui, app: &mut Gallery, compact: bool) {
    let id = Id::unique("guard");
    let rest = ui.visuals().widgets.inactive;
    let font = typography::semibold(ui.style());
    let spacing = ui.spacing();
    let target = ControlLayout::new(ui, ControlRole::Action).minimum;
    let margin = spacing.button_padding.x;
    let gap = spacing.item_spacing.x;
    let local = app.task == 4 && (compact || ui.available_width() < 900.0);
    let commands = captions(app);
    let count = if local { 3 } else { 2 };
    let measure = |caption: &str| {
        let label =
            ui.painter()
                .layout_no_wrap(caption.to_owned(), font.clone(), Color32::PLACEHOLDER);
        let width = 2.0f32.mul_add(margin, label.size().x).max(target.x);
        (label, width)
    };
    let available = ui.available_width() - 8.0;
    let required = commands
        .iter()
        .take(count)
        .map(|(_, name, _)| measure(name).1 + gap)
        .sum::<f32>()
        - gap;
    let targets: Vec<_> = commands
        .iter()
        .take(count)
        .map(|&(command, name, short)| {
            let (caption, width) = measure(if required <= available { name } else { short });
            (command, name, caption, width)
        })
        .collect();
    let context = app.text("Spur H0 · 1:87", "H0 · 1:87");
    let summary = !compact && available - required >= 290.0;
    let navigation = crate::top::Navigation::new(app);
    let inline =
        !compact && available - required >= 76.0 * egui::TextStyle::Body.resolve(ui.style()).size;
    let mut event = None;
    let mut height = if inline { 56.0 } else { target.y + 6.0 };
    if summary {
        let title = ui.fonts_mut(|fonts| fonts.row_height(&font));
        height = height.max(title.ceil() + ui.text_style_height(&egui::TextStyle::Body).ceil());
    }
    let result = protected_surface::show(
        ui,
        id,
        height,
        Layout::right_to_left(Align::Center),
        |strip| {
            let mut clicked = None;
            for (command, name, label, width) in targets {
                let response = strip.button(
                    id.with(command),
                    egui::vec2(width, target.y),
                    name,
                    None,
                    |painter, target| {
                        let (fill, text, edge) = if command == Command::Emergency {
                            (EMERGENCY, Color32::WHITE, Color32::WHITE)
                        } else {
                            (rest.bg_fill, rest.text_color(), rest.bg_stroke.color)
                        };
                        painter.rect(
                            target.rect,
                            rest.corner_radius,
                            fill,
                            Stroke::new(rest.bg_stroke.width, edge),
                            StrokeKind::Inside,
                        );
                        painter.galley(target.rect.center() - label.size() * 0.5, label, text);
                    },
                )?;
                if response.clicked() {
                    clicked.get_or_insert(command);
                }
            }
            if inline {
                event = strip
                    .remaining(|ui| navigation.show(ui, Some(context)))
                    .flatten();
            } else if summary {
                strip.summary("Lindenau", context, "Simulation");
            }
            Ok(clicked)
        },
        |ui| app.work(ui, !inline),
    );
    match result {
        Ok(Some(Command::Emergency)) => app.stop(),
        Ok(Some(Command::PowerOff)) => {
            app.speed = 0.0;
            app.powered = false;
            app.note = app.text("Gleisstrom aus", "Track power off").to_owned();
        }
        Ok(Some(Command::LocoStop)) => app.loco_stop(),
        Ok(None) => app.navigate(event),
        Err(error) => {
            ui.label(error.to_string());
        }
    }
}
