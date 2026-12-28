// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Singular and plural forms for counted messages ("1 item").
//!
//! A counted message has locale keys selected by the language. English uses `<key>_one` and
//! `<key>_other`; Arabic uses the six CLDR categories. Use [`tn!`] instead of `t!` for counted
//! keys so the form always follows the number shown.

/// Locale key for a counted message, using Arabic's six CLDR categories when Arabic is active.
pub(crate) fn plural_key(key: &str, count: usize) -> String {
    plural_key_for(key, count, rust_i18n::locale().as_ref())
}

fn plural_key_for(key: &str, count: usize, locale: &str) -> String {
    let form = if locale == "ar" {
        match count {
            0 => "zero",
            1 => "one",
            2 => "two",
            _ => match count % 100 {
                3..=10 => "few",
                11..=99 => "many",
                _ => "other",
            },
        }
    } else if count == 1 {
        "one"
    } else {
        "other"
    };
    format!("{key}_{form}")
}

/// `t!` for a counted message: picks the locale-specific form by `count` (a `usize`) and passes
/// it, with digit grouping, as `%{count}`. Other `name = value` arguments are passed through.
///
/// `tn!("extract.done", n)` reads the appropriate plural key for the active locale.
macro_rules! tn {
    ($key:literal, $count:expr $(, $name:ident = $value:expr)* $(,)?) => {{
        let count: usize = $count;
        rust_i18n::t!(
            crate::plural::plural_key($key, count),
            count = arke_core::format::format_count(count)
            $(, $name = $value)*
        )
    }}
}

#[cfg(test)]
mod tests {
    use super::plural_key;

    #[test]
    fn one_is_singular_and_everything_else_plural() {
        assert_eq!(plural_key("extract.done", 1), "extract.done_one");
        assert_eq!(plural_key("extract.done", 0), "extract.done_other");
        assert_eq!(plural_key("extract.done", 2), "extract.done_other");
        assert_eq!(plural_key("extract.done", 21), "extract.done_other");
    }

    #[test]
    fn arabic_uses_all_six_cldr_categories() {
        let cases = [
            (0, "zero"),
            (1, "one"),
            (2, "two"),
            (3, "few"),
            (10, "few"),
            (11, "many"),
            (99, "many"),
            (100, "other"),
            (102, "other"),
            (103, "few"),
            (111, "many"),
        ];
        for (count, form) in cases {
            assert_eq!(
                super::plural_key_for("files", count, "ar"),
                format!("files_{form}")
            );
        }
    }

    #[test]
    fn english_reads_naturally_and_chinese_is_unchanged() {
        let en = |n: usize| tn!("extract.done", n, locale = "en").into_owned();
        assert_eq!(en(1), "Extracted 1 file");
        assert_eq!(en(2), "Extracted 2 files");
        assert_eq!(en(0), "Extracted 0 files");
        assert_eq!(en(1234), "Extracted 1,234 files");
        let zh = |n: usize| tn!("extract.done", n, locale = "zh-TW").into_owned();
        assert_eq!(zh(1), "已解壓縮 1 個檔案");
        assert_eq!(zh(3), "已解壓縮 3 個檔案");
        let compressed = tn!("compress.done", 1, name = "a.zip", locale = "en");
        assert_eq!(compressed, "Compressed 1 file into “a.zip”");
    }
}
