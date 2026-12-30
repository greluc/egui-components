//! Suggestions continue the edit when chosen with a pointer.
use egui::accesskit::Role;
use egui::text::{CCursor, CCursorRange};
use egui::{Id, Shape, SurrenderFocusOn};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::inputs::{Annotation, Completion, Proposition, Suggestions};

#[test]
fn click_accepts_and_keeps_the_editor_ready_for_typing() {
    let mut host = Harness::builder().build_ui_state(
        |ui, state: &mut (String, Vec<Completion<u8>>)| {
            let items = [Proposition::new(1, "Rot"), Proposition::new(2, "Blau")];
            let list = if state.1.is_empty() {
                items.as_slice()
            } else {
                &[]
            };
            if let Some(event) = Suggestions::new(Id::unique("colour"), "Farbe").show(
                ui,
                &mut state.0,
                list,
                "Zwei Farben",
            ) {
                state.1.push(event);
            }
        },
        (String::new(), Vec::new()),
    );
    host.get_by_label("Farbe").focus();
    host.run();
    host.get_by_role_and_label(Role::ListBoxOption, "Blau")
        .click();
    host.run();
    assert_eq!(host.state().1, [Completion::Accept(2)], "one acceptance");
    assert!(
        host.get_by_label("Farbe").is_focused(),
        "editor keeps focus"
    );
    host.get_by_label("Farbe").type_text("ß");
    host.run();
    assert_eq!(host.state().0, "ß", "editing continues");
}

#[test]
fn editor_reports_details_selection_and_accessible_errors() {
    let labels = [
        Proposition::new(1, "Blau").detail("Farbe"),
        Proposition::new(2, "Stern").detail("Symbol"),
    ];
    let marks = [
        Annotation::highlight(0, "Ö"),
        Annotation::error(2, "e\u{301}", "Akzent prüfen"),
        Annotation::error(usize::MAX, "Ö", "Nicht vorhanden"),
        Annotation::error(0, "old", "Stale"),
    ];
    let editor = Suggestions::new(Id::unique("description"), "Text")
        .annotations(&marks)
        .max_height(90.0);
    let mut host = Harness::builder().build_ui_state(
        |ui, state: &mut (String, Option<CCursorRange>)| {
            let output = editor.show_response(ui, &mut state.0, &labels, "Zwei Vorschläge");
            state.1 = output.selection;
            assert_eq!(
                output.response.id,
                editor.target().id(),
                "the native editor"
            );
        },
        (String::from("Ö e\u{301}"), None),
    );
    let target = editor.target();
    let closed = host.get_by_label("Text");
    assert_eq!(
        closed.accesskit_node().data().is_expanded(),
        Some(false),
        "initially closed"
    );
    assert_eq!(
        closed.accesskit_node().data().description(),
        Some("Akzent prüfen"),
        "only matching errors"
    );
    target.request_focus(&host.ctx);
    host.run();
    target.select(
        &host.ctx,
        CCursorRange::two(CCursor::new(2), CCursor::new(4)),
    );
    host.run();
    let option = host.get_by_role_and_label(Role::ListBoxOption, "Blau");
    assert_eq!(
        option.accesskit_node().data().description(),
        Some("Farbe"),
        "detail announced"
    );
    let field = host.get_by_role(Role::MultilineTextInput);
    assert_eq!(
        field.accesskit_node().data().is_expanded(),
        Some(true),
        "popup opened"
    );
    assert_eq!(
        field.accesskit_node().data().active_descendant(),
        Some(option.accesskit_node().locate().0),
        "active option"
    );
    assert_eq!(
        host.state().1,
        target.selection(&host.ctx),
        "selection reported"
    );
    assert!(
        host.state().1.is_some_and(|range| !range.is_empty()),
        "combining sequence selected"
    );
}

#[test]
fn a_long_paste_keeps_the_action_and_caret_visible() {
    let editor = Suggestions::new(Id::unique("description"), "Description")
        .max_height(90.0)
        .scroll_to_cursor();
    let mut host = Harness::builder()
        .with_size(egui::vec2(640.0, 400.0))
        .build_ui_state(
            |ui, state: &mut (String, bool)| {
                let output = editor.show_response::<u8>(ui, &mut state.0, &[], "");
                assert!(output.response.rect.height() <= 90.01, "bounded editor");
                state.1 = output
                    .caret
                    .is_some_and(|caret| output.response.rect.contains_rect(caret));
                let action = ui.button("Done");
                assert!(
                    ui.clip_rect().contains_rect(action.rect),
                    "fixed action remains visible"
                );
            },
            (String::new(), false),
        );
    editor.target().request_focus(&host.ctx);
    host.run();
    host.event(egui::Event::Paste("Zeile\n".repeat(80)));
    host.run();
    assert!(host.state().1, "caret at end of pasted text is visible");
    editor
        .target()
        .select(&host.ctx, CCursorRange::one(CCursor::new(0)));
    host.run();
    assert!(host.state().1, "caret at the beginning is visible");
}

#[test]
fn popup_is_local_even_under_alternative_focus_policies() {
    for policy in [
        SurrenderFocusOn::Presses,
        SurrenderFocusOn::Clicks,
        SurrenderFocusOn::Never,
    ] {
        let field = Suggestions::new(Id::unique("name"), "Name");
        let target = field.target();
        let mut host = Harness::builder()
            .with_context_setup(move |ctx| {
                ctx.options_mut(|options| options.input_options.surrender_focus_on = policy);
            })
            .build_ui_state(
                |ui, state: &mut (String, Vec<Completion<u8>>)| {
                    let items = [Proposition::new(1, "Überblick")];
                    let available = if state.1.is_empty() {
                        items.as_slice()
                    } else {
                        &[]
                    };
                    let result = field.show_response(ui, &mut state.0, available, "Ein Treffer");
                    if let Some(event) = result.event {
                        if event == Completion::Accept(1) {
                            "Überblick".clone_into(&mut state.0);
                            target.select(ui.ctx(), CCursorRange::one(CCursor::new(1)));
                        }
                        state.1.push(event);
                    }
                    let _outside = ui.button("Outside");
                },
                (String::new(), Vec::new()),
            );
        target.request_focus(&host.ctx);
        host.run();
        host.get_by_role_and_label(Role::ListBoxOption, "Überblick")
            .click();
        host.run();
        assert_eq!(
            host.state().1,
            [Completion::Accept(1)],
            "pointer selection under {policy:?}"
        );
        host.event(egui::Event::Text("!".into()));
        host.run();
        assert_eq!(
            host.state().0,
            "Ü!berblick",
            "new insertion point under {policy:?}"
        );
        host.state_mut().1.clear();
        host.run();
        host.get_by_label("Outside").click();
        host.run();
        assert_eq!(
            host.state().1,
            [Completion::Dismiss],
            "outside click under {policy:?}"
        );
        assert!(!target.has_focus(&host.ctx), "editor yields focus");
        assert!(host.query_by_role(Role::ListBox).is_none(), "list closed");
        assert_eq!(
            host.ctx
                .options(|options| options.input_options.surrender_focus_on),
            policy,
            "policy unchanged"
        );
    }
}

#[test]
fn stale_marks_do_not_survive_the_draft() {
    let source = "A👩\u{200d}💻ß";
    let marks = [
        Annotation::highlight(1, "👩\u{200d}💻"),
        Annotation::error(4, "ß", "Check letter"),
        Annotation::error(4, "", "Empty span"),
        Annotation::error(0, "A", " "),
    ];
    let editor = Suggestions::new(Id::unique("description"), "Description").annotations(&marks);
    let mut host = Harness::builder().allow_missing_glyphs().build_ui_state(
        |ui, text: &mut String| {
            let _output = editor.show_response::<u8>(ui, text, &[], "");
        },
        source.to_owned(),
    );
    let rendered = |host: &Harness<'_, String>| {
        let mut highlight = false;
        let mut error = false;
        for clip in &host.output().shapes {
            if let Shape::Text(line) = &clip.shape
                && line.galley.text() == host.state()
            {
                for part in &line.galley.job.sections {
                    highlight |= part.format.background.is_opaque();
                    error |= !part.format.underline.is_empty();
                }
            }
        }
        (highlight, error)
    };
    assert_eq!(rendered(&host), (true, true), "both decorations painted");
    "A".clone_into(host.state_mut());
    host.run();
    assert_eq!(rendered(&host), (false, false), "stale decorations removed");
    let field = host.get_by_role(Role::MultilineTextInput);
    assert_eq!(
        field.accesskit_node().data().invalid(),
        None,
        "new draft valid"
    );
    assert_eq!(
        field.accesskit_node().data().error_message(),
        None,
        "no stale correction"
    );
}
