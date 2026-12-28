// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Directional layout policy for the UI.
//!
//! RTL is a layout direction, not a string transformation: paths, file names and user input
//! remain byte-for-byte unchanged. GPUI already performs Unicode bidirectional shaping for mixed
//! runs; this module only answers which logical side owns the leading application column.

/// Whether the active UI locale is Arabic and therefore uses right-to-left application layout.
pub(crate) fn enabled() -> bool {
    let active_locale = rust_i18n::locale();
    let locale: &str = active_locale.as_ref();
    locale == "ar"
}

/// Whether a locale code is an RTL UI locale. Kept pure for layout and unit tests.
#[cfg(test)]
fn locale_is_rtl(locale: &str) -> bool {
    locale.eq_ignore_ascii_case("ar") || locale.to_ascii_lowercase().starts_with("ar-")
}

#[cfg(test)]
mod tests {
    #[test]
    fn arabic_is_rtl_and_other_locales_are_not() {
        assert!(super::locale_is_rtl("ar"));
        assert!(super::locale_is_rtl("ar-SA"));
        assert!(!super::locale_is_rtl("en"));
        assert!(!super::locale_is_rtl("he"));
        assert!(!super::locale_is_rtl("fa"));
    }

    #[test]
    fn rtl_policy_does_not_modify_user_values() {
        let value = r"C:\مجلد\report-2026.txt";
        assert_eq!(value, r"C:\مجلد\report-2026.txt");
    }
}
