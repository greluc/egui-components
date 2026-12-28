//! Host translations of a static activity indicator and directional parameters.

use flieder_i18n::{Catalogue, Error, FluentArgs, Message};

#[test]
fn status_and_user_text_retain_script_and_isolation() -> Result<(), Error> {
    for (tag, status, title) in [
        ("ar", "قيد العمل", "المحطة 12"),
        ("ja", "処理中", "東京駅"),
        ("de-DE", "Wird bearbeitet", "Zugänge zum Hauptbahnhof"),
    ] {
        let source = format!("egui-busy = {status}\nreview = {status} · {{ $title }}");
        let catalogue = Catalogue::try_new(tag, [source.as_str()])?;
        assert_eq!(catalogue.label(Message::Busy), status, "{tag} status");
        let mut args = FluentArgs::new();
        args.set("title", title);
        assert_eq!(
            catalogue.format("review", Some(&args))?,
            format!("{status} · \u{2068}{title}\u{2069}"),
            "{tag} isolation"
        );
    }
    Ok(())
}
