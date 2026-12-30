use flieder_design::{Capabilities, Density, DensityPreference};
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlOptionElement, HtmlSelectElement};

const SIZES: [(&str, Density); 3] = [
    ("compact", Density::Compact),
    ("comfortable", Density::Comfortable),
    ("touch", Density::Touch),
];

fn size_of(value: &str) -> Option<Density> {
    SIZES
        .iter()
        .find(|(key, _)| *key == value)
        .map(|(_, size)| *size)
}

pub(super) fn update(root: &Element, picker: &HtmlSelectElement, devices: Capabilities) {
    let resolve = |size| DensityPreference::fixed(size).resolve(devices, Density::Comfortable);
    let selected = root
        .get_attribute("data-density")
        .as_deref()
        .and_then(size_of)
        .map(resolve);
    for index in 0..picker.length() {
        let Some(option) = picker
            .item(index)
            .and_then(|item| item.dyn_into::<HtmlOptionElement>().ok())
        else {
            continue;
        };
        if let Some(size) = size_of(&option.value()) {
            option.set_disabled(resolve(size) != size);
        }
    }
    let key = SIZES
        .iter()
        .find(|(_, size)| Some(*size) == selected)
        .map_or("automatic", |(key, _)| *key);
    picker.set_value(key);
}
