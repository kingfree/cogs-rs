//! Pure helpers: the original site's privilege rules, id/name parsing and legacy passwords.

use app::models::{
    RESULT_LETTERS, language_extension, language_name, result_details, result_letter_label, result_letter_meaning,
    result_letter_string, result_letters, result_summary,
};
use app::support;

#[test]
fn privileges_follow_the_original_site_rules() {
    for (is_admin, codes, need, expected) in [
        (true, vec![], support::PRI_SETTINGS, true),
        (false, vec![support::PRI_SUPER], support::PRI_SETTINGS, true),
        (false, vec![support::PRI_USER_ADMIN], support::PRI_EDIT_PROBLEM, true),
        (false, vec![support::PRI_USER_ADMIN], support::PRI_SETTINGS, false),
        (false, vec![support::PRI_EDIT_PROBLEM], support::PRI_EDIT_PROBLEM, true),
        (false, vec![support::PRI_EDIT_PROBLEM], support::PRI_SETTINGS, false),
        (false, vec![], support::PRI_EDIT_PROBLEM, false),
    ] {
        assert_eq!(
            support::has_privilege(is_admin, &codes, need),
            expected,
            "{codes:?} needs {need}"
        );
    }
    assert!(support::can_manage(true, &[]));
    assert!(support::can_manage(false, &[11]));
    assert!(!support::can_manage(false, &[]));
}

#[test]
fn id_lists_and_testdata_names_are_parsed_safely() {
    assert_eq!(support::parse_ids("3, 7;12"), vec![3, 7, 12]);
    assert!(support::contains_id("1 2 3", 2));
    assert!(!support::contains_id("1 2 3", 4));
    for name in ["a.in", "b.out", "c.ans", "data-1_2.in"] {
        assert_eq!(support::safe_testdata_name(name).as_deref(), Some(name), "{name}");
    }
    // Directory segments are stripped, so an upload can never escape the problem folder.
    assert_eq!(support::safe_testdata_name("../../evil.in").as_deref(), Some("evil.in"));
    for name in ["", "..", "x.exe", "x.in.txt", "a b.in"] {
        assert_eq!(support::safe_testdata_name(name), None, "{name}");
    }
}

#[test]
fn settings_helpers_clamp_and_fall_back() {
    let mut settings = std::collections::HashMap::new();
    assert_eq!((support::page_size(&settings), support::rank_size(&settings)), (20, 12));
    settings.insert("style_pagesize".to_string(), " 7 ".to_string());
    assert_eq!(support::page_size(&settings), 7);
    settings.insert("style_pagesize".to_string(), "0".to_string());
    assert_eq!(support::page_size(&settings), 1);
    settings.insert("style_pagesize".to_string(), "abc".to_string());
    assert_eq!(support::page_size(&settings), 20);
}

#[test]
fn xml_helpers_read_cdata_plain_tags_and_items() {
    let xml = "<problem><name><![CDATA[A & B]]></name><filename>aplusb</filename></problem>";
    assert_eq!(support::xml_tag(xml, "name").as_deref(), Some("A & B"));
    assert_eq!(support::xml_tag(xml, "filename").as_deref(), Some("aplusb"));
    assert_eq!(support::xml_tag(xml, "missing"), None);
    assert_eq!(support::xml_items("<item>a</item><problem>b</problem>").len(), 2);
    assert_eq!(
        support::xml_escape(r#"<a href="x">&</a>"#),
        "&lt;a href=&quot;x&quot;&gt;&amp;&lt;/a&gt;"
    );
}

#[test]
fn legacy_password_answers_match_plain_text_or_md5() {
    assert_eq!(support::md5_hex("abc"), "900150983cd24fb0d6963f7d28e17f72");
    assert!(support::answers_match("cogs", "COGS"));
    assert!(support::answers_match(&support::md5_hex("cogs"), "cogs"));
    assert!(!support::answers_match("cogs", "other"));
}

#[test]
fn languages_plugins_and_difficulties_keep_the_original_labels() {
    for (id, name, extension) in [
        (0, "Pascal", "pas"),
        (1, "C", "c"),
        (2, "C++", "cpp"),
        (3, "Answer", "zip"),
        (4, "Python", "py"),
        (9, "Unknown", "txt"),
    ] {
        assert_eq!((language_name(id), language_extension(id)), (name, extension));
    }
    assert_eq!(support::plugin_name(2), "逐字节对比");
    assert_eq!(support::plugin_name(9), "未知插件");
    assert_eq!(support::difficulty_name(0), "未定");
    assert_eq!(support::difficulty_name(3), "★★★");
    assert_eq!(support::difficulty_name(11), "11");
}

#[test]
fn result_letters_details_and_summaries_parse_both_formats() {
    for letter in RESULT_LETTERS {
        assert!(result_letter_label(letter).is_some(), "{letter}");
        assert!(result_letter_meaning(letter).is_some(), "{letter}");
    }
    assert_eq!((result_letter_label('X'), result_letter_meaning('X')), (None, None));

    let current = "AWA\n#1 AC 1ms\n#2 WA 2ms";
    assert_eq!(result_letter_string(current), "AWA");
    assert_eq!(result_details(current), vec!["#1 AC 1ms", "#2 WA 2ms"]);
    assert_eq!(result_summary(current), "Unaccepted 2/3");
    assert_eq!(result_summary("AAAA"), "Accepted 4/4");
    assert_eq!(result_summary("Pending"), "Pending");
    assert!(result_letters("").is_empty());
    assert!(result_details("").is_empty());
}
