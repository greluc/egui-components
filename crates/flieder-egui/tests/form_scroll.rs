//! Form fields, focus rings and corrections stay in view at large text sizes.

use egui::accesskit::Role;
use egui::{Id, Key, Shape, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Density, Mode, Theme, metrics};
use flieder_egui::dialog::{self, Choice};
use flieder_egui::inputs::Edit;
use flieder_egui::system::Settings;
use flieder_egui::{Action, Motion, ViewTheme};

const WARNING: &str = "Bitte den vollständigen Namen eingeben.";
const ACCEPT: &str = "Übernehmen";
const CANCEL: &str = "Abbrechen";

#[derive(Default)]
struct State {
    first: String,
    last: String,
    invalid: bool,
}

fn form(ui: &mut Ui, state: &mut State, settings: Settings, mode: Mode) {
    let palette = Theme::Violet.profile(Density::Touch).palette(mode);
    let view = ViewTheme::new(palette, Density::Touch, Motion::Reduced);
    #[cfg(feature = "noto-sans")]
    flieder_egui::typography::apply(ui.style_mut());
    ui.set_style(settings.style(ui.style(), view));
    let opener = ui.add(Action::new(Id::unique("opener"), "Bearbeiten"));
    let choices = [
        Choice::primary(0, ACCEPT, &palette),
        Choice::cancel(1, CANCEL),
    ];
    let _outcome = dialog::form(ui, &opener, true, "Kontaktdaten", &choices, |ui| {
        let _first = Edit::new(Id::unique("first"), "Vorname").show(ui, &mut state.first, "");
        for _ in 0..10 {
            ui.label("Weitere Angaben");
        }
        let _last = Edit::new(Id::unique("last"), "Familienname")
            .error(state.invalid.then_some(WARNING))
            .show(ui, &mut state.last, "");
        !state.invalid
    });
}

#[test]
fn the_footer_stays_visible_when_a_focused_field_gains_a_wrapping_correction()
-> Result<(), &'static str> {
    let settings = Settings::default()
        .with_text_scale(3.0)
        .ok_or("text scale")?;
    let size = egui::vec2(512.0, 720.0);
    for mode in Mode::ALL {
        let builder = Harness::builder()
            .with_size(size)
            .with_pixels_per_point(2.0);
        #[cfg(feature = "noto-sans")]
        let builder = builder.with_context_setup(|ctx| {
            let mut fonts = egui::FontDefinitions::default();
            flieder_egui::typography::install(&mut fonts);
            ctx.set_fonts(fonts);
        });
        let mut host = builder.build_ui_state(
            move |ui, state| form(ui, state, settings, mode),
            State::default(),
        );
        host.run();
        assert!(host.get_by_label("Vorname").is_focused(), "initial focus");
        let primary = host.get_by_role(Role::DefaultButton).rect();
        let cancel = host.get_by_label(CANCEL).rect();
        for rect in [primary, cancel] {
            assert!(
                rect.right() <= size.x && rect.bottom() <= size.y,
                "visible action {rect:?}"
            );
        }
        host.key_press(Key::Tab);
        host.run();
        host.state_mut().invalid = true;
        host.run();
        let last = host.get_by_role_and_label(Role::TextInput, "Familienname");
        assert!(last.is_focused(), "focus in {mode:?}");
        let clearance = f32::from(metrics::FOCUS_GAP + metrics::FOCUS_WIDTH);
        let ring = last.rect().expand(clearance);
        assert!(
            host.output()
                .shapes
                .iter()
                .any(|entry| matches!(&entry.shape, Shape::Rect(frame)
            if frame.rect == last.rect().expand(f32::from(metrics::FOCUS_GAP))
                && entry.clip_rect.contains_rect(ring))),
            "visible focus ring {ring:?}"
        );
        assert!(
            host.output()
                .shapes
                .iter()
                .any(|entry| matches!(&entry.shape, Shape::Text(text)
            if text.galley.text() == WARNING && text.galley.rows.len() > 1
            && entry.clip_rect.contains_rect(text.visual_bounding_rect()))),
            "visible warning"
        );
        assert!(
            host.get_by_label(WARNING).rect().bottom() <= primary.top(),
            "separate footer"
        );
        assert_eq!(host.get_by_label(ACCEPT).rect(), primary, "stable primary");
        assert_eq!(host.get_by_label(CANCEL).rect(), cancel, "stable cancel");
        assert!(
            host.get_by_label(ACCEPT).accesskit_node().is_disabled(),
            "blocked action"
        );
    }
    Ok(())
}
