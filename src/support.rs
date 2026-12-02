use std::collections::HashMap;

use crate::models::{Privilege, Setting, User};

/// Root for submitted source files. Tests point this at a temporary directory so cleanup tests
/// never touch the development storage.
pub fn source_dir() -> String {
    std::env::var("COGS_SOURCE_DIR").unwrap_or_else(|_| "storage/app/private/source".into())
}

pub fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub async fn settings_map() -> laravel::Result<HashMap<String, String>> {
    let rows = Setting::query().get().await?;
    Ok(rows
        .into_iter()
        .filter_map(|row| Some((row.name, row.value?)))
        .collect())
}

pub fn setting_int(settings: &HashMap<String, String>, key: &str, default: i64) -> i64 {
    settings
        .get(key)
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(default)
        .max(1)
}

pub fn page_size(settings: &HashMap<String, String>) -> u64 {
    u64::try_from(setting_int(settings, "style_pagesize", 20)).unwrap_or(20)
}

pub fn rank_size(settings: &HashMap<String, String>) -> u64 {
    u64::try_from(setting_int(settings, "style_ranksize", 12)).unwrap_or(12)
}

pub fn parse_ids(contains: &str) -> Vec<i64> {
    contains
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|part| part.parse().ok())
        .collect()
}

pub fn contains_id(contains: &str, id: i64) -> bool {
    parse_ids(contains).contains(&id)
}

pub fn plugin_name(plugin: i32) -> &'static str {
    match plugin {
        -1 => "交互式",
        0 => "评测插件",
        1 => "简单对比",
        2 => "逐字节对比",
        3 => "提交答案 + 评测插件",
        4 => "提交答案 + 简单对比",
        _ => "未知插件",
    }
}

pub fn difficulty_name(level: i32) -> String {
    if (1..=10).contains(&level) {
        format!("★{}", "★".repeat((level as usize).saturating_sub(1)))
    } else if level <= 0 {
        "未定".into()
    } else {
        format!("{level}")
    }
}

pub fn result_summary(result: Option<&str>) -> String {
    result
        .unwrap_or("Pending")
        .lines()
        .next()
        .unwrap_or("Pending")
        .chars()
        .take(40)
        .collect()
}

pub fn safe_testdata_name(name: &str) -> Option<String> {
    let name = name.rsplit(['/', '\\']).next().unwrap_or(name);
    if name.is_empty() || name.contains("..") {
        return None;
    }
    let ok = name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if ok && (name.ends_with(".in") || name.ends_with(".out") || name.ends_with(".ans")) {
        Some(name.to_string())
    } else {
        None
    }
}

pub const PRI_USER_ADMIN: i32 = 1;
pub const PRI_SUPER: i32 = 2;
pub const PRI_EDIT_PROBLEM: i32 = 11;
pub const PRI_VIEW_PROBLEM: i32 = 12;
pub const PRI_VIEW_DATA: i32 = 13;
pub const PRI_TEST_PROBLEM: i32 = 14;
pub const PRI_EDIT_PAGE: i32 = 15;
pub const PRI_VIEW_PAGE: i32 = 16;
pub const PRI_VIEW_CONTEST: i32 = 31;
pub const PRI_EDIT_CONTEST: i32 = 32;
pub const PRI_VIEW_CODE: i32 = 21;
pub const PRI_EDIT_USER: i32 = 41;
pub const PRI_CATEGORY: i32 = 42;
pub const PRI_GROUP: i32 = 44;
pub const PRI_GRADE: i32 = 43;
pub const PRI_VIEW_USER: i32 = 45;
pub const PRI_EDIT_PRIVILEGE: i32 = 72;
pub const PRI_SETTINGS: i32 = 99;
pub const PRI_MANAGE_GRADER: i32 = 61;
pub const PRI_COMMENT: i32 = 51;

pub fn has_privilege(is_admin: bool, codes: &[i32], need: i32) -> bool {
    if is_admin || codes.contains(&PRI_SUPER) {
        return true;
    }
    if need < 60 && codes.contains(&PRI_USER_ADMIN) {
        return true;
    }
    codes.contains(&need)
}

pub fn can_manage(is_admin: bool, codes: &[i32]) -> bool {
    is_admin || codes.iter().any(|code| (1..100).contains(code))
}

/// A group and every group below it, mirroring the original site's getsubgroup recursion.
pub async fn subgroup_ids(group_id: i32) -> laravel::Result<Vec<i32>> {
    if group_id <= 0 {
        return Ok(Vec::new());
    }
    let groups = crate::models::UserGroup::query().get().await?;
    let mut ids = vec![i64::from(group_id)];
    let mut index = 0;
    while index < ids.len() {
        let current = ids[index];
        for group in &groups {
            if i64::from(group.parent_id) == current && !ids.contains(&group.id) {
                ids.push(group.id);
            }
        }
        index += 1;
    }
    Ok(ids.into_iter().filter_map(|id| i32::try_from(id).ok()).collect())
}

/// Recompute a user's solved count, submission count, and grade with the original site's
/// formula: sum over best scores of (difficulty + 1) * score * weight, where normal problems
/// weigh 2% and contest problems 1% per difficulty level.
pub async fn recalculate_user(user_id: i64) -> laravel::Result<()> {
    use std::collections::HashMap;

    use crate::models::{ContestScore, Problem, Submission};

    let submissions = Submission::query()
        .filter(Submission::user_id.eq(Some(user_id)))
        .get()
        .await?;
    let mut best: HashMap<i64, i32> = HashMap::new();
    for submission in &submissions {
        let score = submission.score;
        best.entry(submission.problem_id)
            .and_modify(|current| *current = (*current).max(score))
            .or_insert(score);
    }
    let contest = ContestScore::query()
        .filter(ContestScore::user_id.eq(Some(user_id)))
        .get()
        .await?;

    let mut ids: Vec<i64> = best.keys().copied().collect();
    ids.extend(contest.iter().map(|row| row.problem_id));
    ids.sort_unstable();
    ids.dedup();
    let difficulties: HashMap<i64, i32> = if ids.is_empty() {
        HashMap::new()
    } else {
        Problem::query()
            .filter(Problem::id.is_in(&ids))
            .get()
            .await?
            .into_iter()
            .map(|problem| (problem.id, problem.difficulty))
            .collect()
    };

    let accepted = best.values().filter(|score| **score == 100).count() as i32;
    let mut grade = 0.0f64;
    for (problem_id, score) in &best {
        let difficulty = f64::from(difficulties.get(problem_id).copied().unwrap_or(0) + 1);
        grade += difficulty * f64::from(*score) * 0.02;
    }
    for row in &contest {
        let difficulty = f64::from(difficulties.get(&row.problem_id).copied().unwrap_or(0) + 1);
        grade += difficulty * f64::from(row.score) * 0.01;
    }

    if let Some(mut user) = User::find(user_id).await? {
        laravel::model::update!(user {
            submitted: i32::try_from(submissions.len()).unwrap_or(i32::MAX),
            accepted,
            grade: grade as i32,
        })
        .await?;
    }
    Ok(())
}

/// Whether a user's group is the target group or one of its descendants.
pub async fn group_allows(user: &User, group_id: i32) -> laravel::Result<bool> {
    if group_id <= 0 {
        return Ok(true);
    }
    Ok(subgroup_ids(group_id).await?.contains(&user.group_id))
}

/// The enabled privilege codes of one user, for permission checks in handlers.
pub async fn privilege_codes(user: &User) -> laravel::Result<Vec<i32>> {
    Ok(Privilege::query()
        .filter(Privilege::user_id.eq(Some(user.id)) & Privilege::enabled.eq(true))
        .get()
        .await?
        .into_iter()
        .map(|row| row.privilege)
        .collect())
}

/// Whether a user holds the privilege, following the original site's rules for
/// `管理用户` and `超级用户`.
pub async fn can(user: &User, need: i32) -> laravel::Result<bool> {
    let codes = privilege_codes(user).await?;
    Ok(has_privilege(user.is_admin, &codes, need))
}

pub fn privilege_catalog() -> Vec<(i32, &'static str)> {
    vec![
        (0, "普通用户"),
        (1, "管理用户"),
        (2, "超级用户"),
        (21, "查看代码"),
        (11, "修改题目"),
        (12, "查看题目"),
        (13, "查看数据"),
        (14, "测试题目"),
        (15, "修改页面"),
        (16, "查看页面"),
        (31, "查看比赛"),
        (32, "修改比赛"),
        (33, "拥有比赛"),
        (51, "发表评论"),
        (52, "管理评论"),
        (41, "修改用户"),
        (45, "查看用户"),
        (43, "生成等级"),
        (44, "分组管理"),
        (42, "分类管理"),
        (61, "管理评测"),
        (72, "修改权限"),
        (99, "参数设置"),
    ]
}

pub fn privilege_name(code: i32) -> &'static str {
    privilege_catalog()
        .into_iter()
        .find(|(id, _)| *id == code)
        .map(|(_, name)| name)
        .unwrap_or("未知权限")
}

pub fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn xml_tag(xml: &str, tag: &str) -> Option<String> {
    let cdata = format!("<{tag}><![CDATA[");
    if let Some(start) = xml.find(&cdata) {
        let rest = &xml[start + cdata.len()..];
        let end = rest.find("]]>")?;
        return Some(rest[..end].to_string());
    }
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = xml.find(&open)? + open.len();
    let end = xml[start..].find(&close)? + start;
    Some(xml[start..end].trim().to_string())
}

pub fn xml_items(xml: &str) -> Vec<String> {
    let mut items = Vec::new();
    for tag in ["item", "problem"] {
        let open = format!("<{tag}>");
        let close = format!("</{tag}>");
        let mut rest = xml;
        while let Some(start) = rest.find(&open) {
            let after = &rest[start + open.len()..];
            if let Some(end) = after.find(&close) {
                items.push(after[..end].to_string());
                rest = &after[end + close.len()..];
            } else {
                break;
            }
        }
    }
    items
}

pub fn answers_match(stored: &str, given: &str) -> bool {
    if stored.eq_ignore_ascii_case(given) {
        return true;
    }
    md5_hex(given).eq_ignore_ascii_case(stored)
}

pub fn md5_hex(input: &str) -> String {
    use md5::{Digest, Md5};
    let mut hasher = Md5::new();
    hasher.update(input.as_bytes());
    format!("{:x}", hasher.finalize())
}
