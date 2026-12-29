//! Host pack selection across catalogue and language changes.

use egui::accesskit::{Role, Toggled};
use egui::{Id, Key};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Mode, Palette, Rgb};
use flieder_egui::{appearance, theme_picker};

#[derive(Clone, Copy, Eq, Hash, PartialEq, Debug)]
enum Pack {
    Coast,
    Forest,
}

struct Catalogue {
    chosen: Pack,
    keys: &'static [Pack],
    language: &'static str,
}

#[test]
fn keyboard_selects_the_second_of_two_packs_with_the_same_accent() {
    for mode in Mode::ALL {
        let mut host = Harness::builder().build_ui_state(
            move |ui, state: &mut Catalogue| {
                appearance::apply(ui.style_mut(), &Palette::new(mode, Rgb::TEAL));
                theme_picker::show_packs(
                    ui,
                    Id::unique("packs"),
                    &mut state.chosen,
                    state.keys.iter().copied(),
                    |key| match (key, state.language) {
                        (Pack::Coast, "de-DE") => "Küste",
                        (Pack::Forest, "de-DE") => "Wald",
                        (Pack::Coast, _) => "Coast",
                        (Pack::Forest, _) => "Forest",
                    },
                );
            },
            Catalogue {
                chosen: Pack::Coast,
                keys: &[Pack::Coast, Pack::Forest],
                language: "en-GB",
            },
        );
        host.get_by_label("Forest").focus();
        host.run();
        host.key_press(Key::Enter);
        host.run();
        assert_eq!(
            host.state().chosen,
            Pack::Forest,
            "{mode:?} uses pack identity"
        );
        let id = host.get_by_label("Forest").accesskit_node().id();
        host.state_mut().keys = &[Pack::Forest, Pack::Coast];
        host.state_mut().language = "de-DE";
        host.run();
        let second = host.get_by_role_and_label(Role::Button, "Wald");
        assert!(second.is_focused(), "{mode:?} focus survives a reorder");
        assert_eq!(second.accesskit_node().id(), id, "{mode:?} stable pack ID");
        assert_eq!(
            second.accesskit_node().toggled(),
            Some(Toggled::True),
            "{mode:?} selected pack"
        );
        host.state_mut().keys = &[Pack::Coast];
        host.run();
        assert_eq!(
            host.state().chosen,
            Pack::Forest,
            "{mode:?} retain missing choice"
        );
        assert_eq!(
            host.get_by_label("Küste").accesskit_node().toggled(),
            Some(Toggled::False),
            "{mode:?} no silent fallback"
        );
        host.get_by_label("Küste").click();
        host.run();
        assert_eq!(
            host.state().chosen,
            Pack::Coast,
            "{mode:?} explicit replacement"
        );
    }
}

#[test]
fn disabled_translated_pack_names_wrap_without_changing_the_selection() {
    let long = "Benutzerdefiniertes Farbschema mit dunklem Hintergrund";
    for scale in [1.5, 2.0] {
        let mut host = Harness::builder()
            .with_pixels_per_point(scale)
            .with_size(egui::vec2(180.0, 480.0))
            .build_ui_state(
                |ui, chosen| {
                    ui.add_enabled_ui(false, |ui| {
                        theme_picker::show_packs(
                            ui,
                            Id::unique("user"),
                            chosen,
                            ["custom"],
                            |_| long,
                        );
                    });
                },
                "saved",
            );
        let entry = host.get_by_label(long);
        assert!(entry.accesskit_node().is_disabled(), "disabled at {scale}");
        assert!(entry.rect().right() <= 180.0, "wrapped name at {scale}");
        entry.click();
        host.run();
        assert_eq!(*host.state(), "saved", "preserve selection at {scale}");
    }
}
