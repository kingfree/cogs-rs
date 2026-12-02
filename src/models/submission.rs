use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Problem, User};

#[model]
pub struct Submission {
    pub id: i64,
    pub problem_id: i64,
    pub user_id: Option<i64>,
    #[default]
    pub language: i32,
    pub result: Option<String>,
    #[default]
    pub score: i32,
    #[default]
    pub memory: i32,
    #[default]
    pub accepted: i32,
    #[default]
    pub submitted_at: i32,
    pub ip: Option<String>,
    #[default]
    pub runtime: i32,
    pub source_path: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub problem: BelongsTo<Problem>,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}

impl Submission {
    pub fn language_name(&self) -> &'static str {
        language_name(self.language)
    }

    /// The per-point letters of this submission's result (see [`result_letters`]).
    pub fn result_letters(&self) -> Vec<char> {
        result_letters(self.result.as_deref().unwrap_or_default())
    }

    /// A one-line human summary of this submission's result.
    pub fn result_summary(&self) -> String {
        result_summary(self.result.as_deref().unwrap_or_default())
    }

    /// The human-readable per-point lines of this submission's result.
    pub fn result_details(&self) -> Vec<&str> {
        result_details(self.result.as_deref().unwrap_or_default())
    }
}

pub fn language_name(language: i32) -> &'static str {
    match language {
        0 => "Pascal",
        1 => "C",
        2 => "C++",
        3 => "Answer",
        4 => "Python",
        _ => "Unknown",
    }
}

pub fn language_extension(language: i32) -> &'static str {
    match language {
        0 => "pas",
        1 => "c",
        2 => "cpp",
        3 => "zip",
        4 => "py",
        _ => "txt",
    }
}

/// The letters of the original COGS per-point result protocol (include/func.php:212-252).
pub const RESULT_LETTERS: [char; 10] = ['A', 'W', 'T', 'M', 'E', 'R', 'C', 'D', 'N', 'P'];

/// The short label of a result letter, e.g. `AC` for `A`.
pub fn result_letter_label(letter: char) -> Option<&'static str> {
    Some(match letter {
        'A' => "AC",
        'W' => "WA",
        'T' => "TLE",
        'M' => "MLE",
        'E' => "RE",
        'R' => "No Output",
        'C' => "Compile Error",
        'D' => "No Data",
        'N' => "No Source",
        'P' => "Partial",
        _ => return None,
    })
}

/// The Chinese meaning of a result letter, matching the original 评测信息 table.
pub fn result_letter_meaning(letter: char) -> Option<&'static str> {
    Some(match letter {
        'A' => "答案正确",
        'W' => "答案错误",
        'T' => "超过时间限制",
        'M' => "超过内存限制",
        'E' => "运行时错误",
        'R' => "没有输出文件",
        'C' => "编译错误",
        'D' => "没有测试点数据",
        'N' => "没有源代码",
        'P' => "答案部分正确",
        _ => return None,
    })
}

/// Parse the leading per-point letter block of a stored result.
///
/// Both the current format (`AWAWT` followed by `#N ...` detail lines) and legacy
/// pure-letter results (including the original 20-per-line wrapping) are accepted.
/// Lines before the human-readable details that contain only protocol letters are
/// collected; parsing stops at the first line with any other character.
pub fn result_letters(result: &str) -> Vec<char> {
    let mut letters = Vec::new();
    for line in result.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if letters.is_empty() {
                continue;
            }
            break;
        }
        if trimmed.chars().all(|letter| RESULT_LETTERS.contains(&letter)) {
            letters.extend(trimmed.chars());
        } else {
            break;
        }
    }
    letters
}

/// The per-point letters as a single string, e.g. `"AWAWT"` for three passes out of five.
pub fn result_letter_string(result: &str) -> String {
    result_letters(result).into_iter().collect()
}

/// The human-readable lines that follow the per-point letter block.
pub fn result_details(result: &str) -> Vec<&str> {
    let lines: Vec<&str> = result.lines().collect();
    let mut index = 0;
    while index < lines.len() {
        let trimmed = lines[index].trim();
        if trimmed.is_empty() || trimmed.chars().all(|letter| RESULT_LETTERS.contains(&letter)) {
            index += 1;
        } else {
            break;
        }
    }
    lines[index..].to_vec()
}

/// A one-line human summary of a stored result.
///
/// For protocol results this is `Accepted 5/5` or `Unaccepted 3/5`; for legacy text
/// results (for example `Accepted 3/5` or `Pending`) the first line is returned.
pub fn result_summary(result: &str) -> String {
    let letters = result_letters(result);
    if letters.is_empty() {
        return result.lines().next().unwrap_or("Pending").chars().take(40).collect();
    }
    let passed = letters.iter().filter(|letter| **letter == 'A').count();
    let status = if passed == letters.len() {
        "Accepted"
    } else {
        "Unaccepted"
    };
    format!("{status} {passed}/{}", letters.len())
}
