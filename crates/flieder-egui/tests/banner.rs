//! Short localised captions preserve names and space at very large system text sizes.

use egui::accesskit::Role;
use egui::{Color32, Event, Id, Modifiers, PointerButton, Rect, Shape, Style, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::banner::{self, Caption};
use flieder_egui::design::{Mode, Palette};
use flieder_egui::system::Settings;
use flieder_egui::{Density, Motion, ViewTheme, first_presses, status, typography};

const READY: Caption<'static> = Caption::new("Export ist bereit zum Start", "Bereit");
const HELD: Caption<'static> = Caption::new("Export ist vorübergehend angehalten", "Halt");
const HOLD: Caption<'static> = Caption::new("Export sofort anhalten", "Pause");
const RESUME: Caption<'static> = Caption::new("Export zur Fortsetzung freigeben", "Frei\ngeben");
const DETAIL: &str = "Der aktuelle Entwurf bleibt bis zur Bestätigung gespeichert.";

struct Host {
    scale: f32,
    held: bool,
    symbol: Rect,
}

fn draw(ui: &mut Ui, host: &mut Host) {
    let mut baseline = Style::default();
    typography::apply(&mut baseline);
    let Some(settings) = Settings::default().with_text_scale(host.scale) else {
        return;
    };
    let view = ViewTheme::new(Palette::brand(Mode::Dark), Density::Touch, Motion::Reduced);
    ui.set_style(settings.style(&baseline, view));
    let (state, command) = if host.held {
        (HELD, RESUME)
    } else {
        (READY, HOLD)
    };
    let action = banner::show(
        ui,
        Id::unique(("export", host.held)),
        state,
        command,
        |painter, rect| {
            host.symbol = rect;
            painter.circle_filled(rect.center(), rect.width() * 0.5, Color32::WHITE);
        },
    );
    if host.held {
        if action.clicked() {
            host.held = false;
        }
    } else if first_presses(ui, &action) != 0 {
        host.held = true;
    }
    let history = status::details(ui, Id::unique("details"), "Meldungen", &[DETAIL]);
    assert!(
        history.rect.top() >= action.rect.bottom().max(host.symbol.bottom()) + 12.0
            && history.rect.bottom() <= ui.ctx().content_rect().bottom()
            && history.rect.height() >= 48.0,
        "details separate from fixed controls {:?}",
        history.rect
    );
}

fn verify(host: &Harness<'_, Host>, state: &str, action: &str, caption: &str) {
    let bounds = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 204.0));
    let label = host.get_by_role_and_label(Role::Status, state).rect();
    let command = host.get_by_role_and_label(Role::Button, action).rect();
    let history = host.get_by_role_and_label(Role::ScrollView, "Meldungen");
    assert!(
        history.rect().top() >= label.bottom().max(command.bottom()) + 12.0
            && history.rect().bottom() <= 300.0,
        "accessible history bounds {:?}",
        history.rect()
    );
    let full = history.get_by_role_and_label(Role::Label, DETAIL);
    assert_eq!(full.value().as_deref(), Some(DETAIL), "full message");
    assert!(
        bounds.contains_rect(label) && bounds.contains_rect(command),
        "visible band {label:?} {command:?}"
    );
    assert!(
        command.width() >= 48.0 && command.height() >= 48.0,
        "full target"
    );
    assert!(
        label.right() + 12.0 <= command.left(),
        "separate status and action"
    );
    assert!(
        label.contains_rect(host.state().symbol),
        "symbol inside status"
    );
    let mut found = false;
    for shape in &host.output().shapes {
        if let Shape::Text(text) = &shape.shape {
            if text.galley.text() == DETAIL {
                assert!(
                    shape.clip_rect.top() >= command.bottom().max(label.bottom()),
                    "details never overlap"
                );
                continue;
            }
            let rect = Rect::from_min_size(text.pos, text.galley.size());
            assert!(
                bounds.contains_rect(rect) && shape.clip_rect.contains_rect(rect),
                "fully visible {rect:?}"
            );
            assert!(
                !host.state().symbol.intersects(rect),
                "symbol has its own area"
            );
            let size = text
                .galley
                .job
                .sections
                .first()
                .map(|section| section.format.font_id.size);
            assert_eq!(size, Some(16.0 * host.state().scale), "full text scale");
            found |= text.galley.text() == caption;
        }
    }
    assert!(found, "painted translation {caption}");
}

#[test]
fn the_first_frame_after_resize_and_command_change_stays_readable() {
    for scale in [2.25, 3.0] {
        let builder = Harness::builder();
        #[cfg(feature = "noto-sans")]
        let builder = builder.with_context_setup(|ctx| {
            let mut fonts = egui::FontDefinitions::default();
            typography::install(&mut fonts);
            ctx.set_fonts(fonts);
        });
        let mut host = builder
            .with_size(egui::vec2(1400.0, 600.0))
            .with_pixels_per_point(2.0)
            .build_ui_state(
                draw,
                Host {
                    scale: 1.0,
                    held: false,
                    symbol: Rect::NOTHING,
                },
            );
        host.run();
        let initial = host
            .get_by_label("Export sofort anhalten")
            .accesskit_node()
            .id();
        host.state_mut().scale = scale;
        host.set_size(egui::vec2(400.0, 300.0));
        host.step();
        verify(
            &host,
            "Export ist bereit zum Start",
            "Export sofort anhalten",
            "Pause",
        );
        let control = host.get_by_label("Export sofort anhalten");
        assert_eq!(control.accesskit_node().id(), initial, "stable command");
        let pos = control.rect().center();
        let pointer = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        host.event(Event::PointerMoved(pos));
        host.event(pointer(true));
        host.step();
        assert!(host.state().held, "immediate activation");
        host.step();
        verify(
            &host,
            "Export ist vorübergehend angehalten",
            "Export zur Fortsetzung freigeben",
            "Frei\ngeben",
        );
        host.event(pointer(false));
        host.run();
        assert!(
            host.state().held,
            "release cannot activate the replacement command"
        );
        host.get_by_label("Export zur Fortsetzung freigeben")
            .click_accesskit();
        host.run();
        assert!(!host.state().held, "separate resume action");
    }
}
