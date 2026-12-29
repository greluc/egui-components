//! Immediate filtering, deliberate result navigation and polite summaries.

use egui::accesskit::{Live, Role};
use egui::{Event, Id, Key};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::{Field, SearchEvent};

#[derive(Default)]
struct List {
    filter: String,
    events: Vec<SearchEvent>,
}

fn search() -> Harness<'static, List> {
    let mut host = Harness::builder().build_ui_state(
        |ui, list: &mut List| {
            let count = format!("{} Treffer", 9 - list.filter.len());
            list.events.extend(Field::search_with_results(
                ui,
                Id::unique("search"),
                "Suchen",
                &mut list.filter,
                "Suche leeren",
                &count,
            ));
        },
        List::default(),
    );
    host.key_press(Key::Tab);
    host.run();
    host
}

fn assert_count(host: &Harness<'_, List>, count: &str) {
    let result = host.get_by_role(Role::Status);
    assert_eq!(
        result.accesskit_node().label().as_deref(),
        Some(count),
        "translated summary"
    );
    assert_eq!(
        result.accesskit_node().live(),
        Live::Polite,
        "polite announcement"
    );
}

#[test]
fn rapid_input_filters_now_and_announces_once_after_half_a_second() {
    let mut host = search();
    let input = host.get_by_role_and_label(Role::SearchInput, "Suchen");
    assert!(input.is_focused());
    assert!(host.get_by_role(Role::Label).rect().bottom() <= input.rect().top());
    assert!(host.query_by_label("Suche leeren").is_none());
    for (time, key, filter) in [(1.0, "a", "a"), (1.3, "b", "ab"), (1.6, "c", "abc")] {
        host.input_mut().time = Some(time);
        host.input_mut().events.push(Event::Text(key.into()));
        host.step();
        assert_eq!(host.state().filter, filter);
        assert_count(&host, "9 Treffer");
    }
    assert_eq!(host.state().events, [SearchEvent::Changed; 3]);
    host.input_mut().time = Some(2.099);
    host.step();
    assert_count(&host, "9 Treffer");
    host.input_mut().time = Some(2.1);
    host.step();
    assert_count(&host, "6 Treffer");
}

#[test]
fn down_requests_results_and_the_button_returns_focus() {
    let mut host = search();
    host.event(Event::Text("x".into()));
    host.run();
    host.key_press(Key::ArrowDown);
    host.run();
    host.get_by_role_and_label(Role::Button, "Suche leeren")
        .click();
    host.run();
    assert_eq!(host.state().filter, "");
    assert!(host.get_by_role(Role::SearchInput).is_focused());
    assert!(host.query_by_label("Suche leeren").is_none());
    assert_eq!(
        host.state().events,
        [
            SearchEvent::Changed,
            SearchEvent::EnterResults,
            SearchEvent::Changed
        ]
    );
}

#[test]
fn escape_clears_before_leaving_the_search() {
    let mut host = search();
    host.event(Event::Text("x".into()));
    host.run();
    for focused in [true, false] {
        host.key_press(Key::Escape);
        host.run();
        assert_eq!(host.state().filter, "");
        assert_eq!(host.get_by_role(Role::SearchInput).is_focused(), focused);
    }
    assert_eq!(
        host.state().events,
        [
            SearchEvent::Changed,
            SearchEvent::Changed,
            SearchEvent::Left
        ]
    );
}
