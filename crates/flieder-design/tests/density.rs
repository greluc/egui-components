//! The saved choice survives input and device changes.

use flieder_design::{Capabilities, Density, DensityPreference, Input};

#[test]
fn desktop_defaults_and_explicit_choices_respect_the_available_devices() {
    use Capabilities::{Hybrid, Precise, Touch, Unknown};
    use Density::{Comfortable, Compact};
    use DensityPreference as Choice;

    for (desktop, fallback) in [
        (Compact, Compact),
        (Comfortable, Comfortable),
        (Density::Touch, Comfortable),
    ] {
        for (choice, precise, hybrid) in [
            (Choice::Automatic, fallback, Density::Touch),
            (Choice::Compact, Compact, Compact),
            (Choice::Comfortable, Comfortable, Comfortable),
            (Choice::Touch, fallback, Density::Touch),
        ] {
            for (capabilities, expected) in [
                (Precise, precise),
                (Hybrid, hybrid),
                (Touch, Density::Touch),
                (Unknown, precise),
                (Hybrid, hybrid),
            ] {
                assert_eq!(
                    choice.resolve(capabilities, desktop),
                    expected,
                    "{choice:?} on {capabilities:?} with desktop default {desktop:?}",
                );
            }
        }
    }
    assert_eq!(Choice::default(), Choice::Automatic, "safe default");
    assert_eq!(
        Choice::default().resolve(Capabilities::default(), Density::default()),
        Comfortable,
        "unknown device"
    );
    assert_eq!(
        Compact.for_input(Input::Touch),
        Density::Touch,
        "the two-capability API stays conservative"
    );
}
