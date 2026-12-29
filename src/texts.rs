use std::fmt::Display;
use std::sync::OnceLock;

use coldplate_i18n::Catalogue;
pub(crate) use coldplate_i18n::{fill, language, tr_later};

static EMBEDDED: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/catalogues.rs"));

fn catalogues() -> &'static [(&'static str, Catalogue)] {
    static ALL: OnceLock<Vec<(&str, Catalogue)>> = OnceLock::new();
    ALL.get_or_init(|| {
        EMBEDDED
            .iter()
            .map(|&(code, po)| (code, Catalogue::parse(po)))
            .collect()
    })
}

fn own() -> Option<&'static Catalogue> {
    let spoken = language();
    catalogues()
        .iter()
        .find_map(|(code, catalogue)| (*code == spoken).then_some(catalogue))
}

pub fn set_language(code: Option<&str>) {
    let known = coldplate_i18n::languages()
        .iter()
        .find(|known| Some(known.code) == code);
    coldplate_i18n::set_language(
        known.map_or_else(coldplate_i18n::system_language, |known| known.code),
    );
}

pub(crate) fn tr(text: &str) -> String {
    let said = own().map_or(text, |own| own.get(text));
    if said == text {
        return coldplate_i18n::tr(text);
    }
    said.to_owned()
}

pub(crate) fn trf(text: &str, values: &[&dyn Display]) -> String {
    fill(&tr(text), values)
}

pub(crate) fn trc(context: &str, text: &str) -> String {
    let said = own().map_or(text, |own| own.get_in(context, text));
    if said == text {
        return coldplate_i18n::trc(context, text);
    }
    said.to_owned()
}

pub(crate) fn trn(one: &str, many: &str, count: usize, values: &[&dyn Display]) -> String {
    let said = own().map_or(one, |own| own.get_counted(one, many, count));
    if said == one || said == many {
        return coldplate_i18n::trn(one, many, count, values);
    }
    coldplate_i18n::trn(said, said, count, values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_is_one_coldplates_texts_have_too() {
        for (code, _) in catalogues() {
            assert!(
                coldplate_i18n::languages()
                    .iter()
                    .any(|known| known.code == *code),
                "{code}"
            );
        }
        assert!(!catalogues().is_empty());
    }

    #[test]
    fn german_comes_from_both_catalogues() {
        let _here = coldplate_i18n::confine_to_thread();
        assert_eq!(tr("Create Copy"), "Create Copy");
        set_language(Some("de"));
        assert_eq!(language(), "de");
        assert_ne!(tr("Create Copy"), "Create Copy");
        assert_eq!(tr("Save"), "Speichern");
        assert_eq!(trf("output {0}", &[&3]), "Ausgang 3");
        let left = |n| trn("About {n} minute left", "About {n} minutes left", n, &[]);
        assert!(left(1).contains('1') && !left(1).contains("left"));
        assert!(left(4).contains('4') && left(4) != left(1).replace('1', "4"));
    }

    #[test]
    fn an_unknown_language_is_the_systems() {
        let _here = coldplate_i18n::confine_to_thread();
        set_language(Some("de"));
        set_language(Some("tlh"));
        assert_eq!(language(), coldplate_i18n::system_language());
        set_language(Some("de"));
        set_language(None);
        assert_eq!(language(), coldplate_i18n::system_language());
    }
}
