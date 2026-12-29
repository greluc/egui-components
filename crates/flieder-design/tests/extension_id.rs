//! Namespace identity shared by theme and language extensions.

use std::error::Error;

use flieder_design::ExtensionId;

#[test]
fn extension_names_are_unambiguous_and_bounded() -> Result<(), Box<dyn Error>> {
    let name = "org.example.map-view";
    let key = ExtensionId::parse(name)?;
    assert_eq!(key.as_str(), name, "exact lookup");
    assert_eq!(key.to_string(), name, "diagnostic name");
    for invalid in [
        "", "map", ".x", "x.", "x..y", "x.y-", "x.-y", "X.y", "a.b_c", "a.å",
    ] {
        assert!(ExtensionId::parse(invalid).is_err(), "rejected {invalid}");
    }
    let longest = format!("a.{}", "b".repeat(126));
    assert!(ExtensionId::parse(&longest).is_ok(), "128 bytes");
    assert!(
        ExtensionId::parse(&format!("{longest}c")).is_err(),
        "129 bytes"
    );
    Ok(())
}
