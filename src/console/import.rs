use std::collections::{HashMap, HashSet};

use laravel::console::{Console, command};
use laravel::db::{self, Value, Values};
use laravel::hash;
use laravel::time::Timestamp;

const DUMP_PATH: &str = "app/legacy/sql/cogs.sql";
const DEBUG_PASSWORD: &str = "cogs";
const BATCH_ROWS: usize = 500;

const TABLES: [&str; 14] = [
    "privileges",
    "settings",
    "mails",
    "pages",
    "contest_scores",
    "contest_rounds",
    "contest_series",
    "submissions",
    "comments",
    "problem_tags",
    "problems",
    "user_groups",
    "categories",
    "users",
];

/// 从 phpMyAdmin SQL 备份导入 COGS 数据（纯 Rust）。
#[command("cogs:import")]
pub async fn import(console: &mut Console) -> laravel::Result<()> {
    let path = laravel::config().app.storage_path(DUMP_PATH);
    let bytes = std::fs::read(&path)
        .map_err(|error| laravel::Error::msg(format!("无法读取备份文件 {}：{error}", path.display())))?;
    let sql = String::from_utf8_lossy(&bytes);

    console.info(format!(
        "读取 {}（{:.1} MiB），生成统一密码 bcrypt…",
        path.display(),
        bytes.len() as f64 / 1024.0 / 1024.0
    ));
    let password = String::from(hash::make(DEBUG_PASSWORD).await?);
    let stamp = laravel::now().timestamp();

    let counts = db::transaction(async |_tx| {
        clear_tables().await?;
        import_rows(&sql, &password, stamp).await
    })
    .await?;

    print_counts(console, &counts);
    crate::site_copy::apply().await?;

    let total: u64 = counts.values().sum();
    console.info(format!(
        "导入完成，共 {total} 行。调试口令：{DEBUG_PASSWORD}（也兼容原 MD5 密码）。"
    ));

    Ok(())
}

async fn clear_tables() -> laravel::Result<()> {
    // 这些查询与回调的 tx 走同一连接，因此在事务回调内自动加入该事务。
    for table in TABLES {
        db::table(table).delete().await?;
    }
    Ok(())
}

async fn import_rows(sql: &str, password: &str, stamp: Timestamp) -> laravel::Result<HashMap<&'static str, u64>> {
    let mut parser = DumpParser::new(sql);
    let mut context = ImportContext {
        password: password.to_owned(),
        stamp,
        used_emails: HashSet::new(),
    };
    let mut counts: HashMap<&'static str, u64> = HashMap::new();
    let mut batches: HashMap<&'static str, Vec<Values>> = HashMap::new();

    while let Some(insert) = parser.next_insert()? {
        for row in insert.rows {
            let record = Record {
                columns: &insert.columns,
                values: &row,
            };
            let Some(mapped) = map_row(&insert.table, &record, &mut context) else {
                continue;
            };
            let table = mapped.table;
            *counts.entry(table).or_default() += 1;

            let batch = batches.entry(table).or_default();
            batch.push(mapped.into_values());
            if batch.len() >= BATCH_ROWS {
                let rows = std::mem::take(batch);
                db::table(table).insert(rows).await?;
            }
        }
    }

    for (table, rows) in batches {
        if !rows.is_empty() {
            db::table(table).insert(rows).await?;
        }
    }

    Ok(counts)
}

fn print_counts(console: &mut Console, counts: &HashMap<&'static str, u64>) {
    console.line(format!("{:<18}{:>8}", "表", "行数"));
    for table in TABLES {
        let count = counts.get(table).copied().unwrap_or(0);
        console.line(format!("{table:<18}{count:>8}"));
    }
}

struct ImportContext {
    password: String,
    stamp: Timestamp,
    used_emails: HashSet<String>,
}

struct MappedRow {
    table: &'static str,
    columns: Vec<(&'static str, Datum)>,
}

impl MappedRow {
    fn new(table: &'static str, columns: Vec<(&'static str, Datum)>) -> Self {
        Self { table, columns }
    }

    fn into_values(self) -> Values {
        let mut values = Values::new();
        for (column, value) in self.columns {
            values = values.set(column, value);
        }
        values
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Datum {
    Integer(i64),
    OptionalInteger(Option<i64>),
    Text(String),
    OptionalText(Option<String>),
    Bool(bool),
    Timestamp(Timestamp),
}

impl From<Datum> for Value<'static> {
    fn from(value: Datum) -> Self {
        match value {
            Datum::Integer(value) => Self::BigInteger(Some(value)),
            Datum::OptionalInteger(value) => Self::BigInteger(value),
            Datum::Text(value) => Self::Text(Some(value.into())),
            Datum::OptionalText(value) => Self::Text(value.map(Into::into)),
            Datum::Bool(value) => Self::Boolean(Some(value)),
            Datum::Timestamp(value) => Self::Timestamp(Some(value)),
        }
    }
}

fn unique_email(username: &str, uid: i64, email: Option<String>, used: &mut HashSet<String>) -> String {
    let mut candidate = email.unwrap_or_default().trim().to_owned();
    if candidate.is_empty() || !candidate.contains('@') {
        candidate = format!("{username}@cogs.local");
    }

    let base = candidate.clone();
    let mut suffix = 1;
    while used.contains(&candidate.to_lowercase()) {
        candidate = format!("{uid}-{suffix}-{base}");
        suffix += 1;
    }

    used.insert(candidate.to_lowercase());
    candidate
}

fn map_row(table: &str, record: &Record<'_>, context: &mut ImportContext) -> Option<MappedRow> {
    let stamp = context.stamp;

    match table {
        "userinfo" => {
            let uid = record.int("uid", 0);
            let username = record
                .text("usr")
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| format!("user{uid}"));
            let name = record
                .text("nickname")
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| username.clone());
            let email = unique_email(&username, uid, record.text("email"), &mut context.used_emails);

            Some(MappedRow::new(
                "users",
                vec![
                    ("id", Datum::Integer(uid)),
                    ("username", Datum::Text(username)),
                    ("name", Datum::Text(name)),
                    ("email", Datum::Text(email)),
                    ("real_name", Datum::OptionalText(record.text("realname"))),
                    ("memo", Datum::OptionalText(record.text("memo"))),
                    ("password", Datum::Text(context.password.clone())),
                    ("legacy_password", Datum::OptionalText(record.text("pwdhash"))),
                    ("is_admin", Datum::Bool(record.int("admin", 0) != 0 || uid == 1)),
                    ("read_force", Datum::Integer(record.int("readforce", 0))),
                    ("accepted", Datum::Integer(record.int("accepted", 0))),
                    ("submitted", Datum::Integer(record.int("submited", 0))),
                    ("grade", Datum::Integer(record.int("grade", 0))),
                    ("group_id", Datum::Integer(record.int("gbelong", 1))),
                    ("last_ip", Datum::OptionalText(record.text("lastip"))),
                    ("password_tip", Datum::OptionalText(record.text("pwdtipques"))),
                    ("password_tip_answer", Datum::OptionalText(record.text("pwdtipanshash"))),
                    ("registered_at", Datum::Integer(record.int("regtime", 0))),
                    ("created_at", Datum::Timestamp(stamp)),
                    ("updated_at", Datum::Timestamp(stamp)),
                ],
            ))
        }
        "category" => {
            let caid = record.int("caid", 0);
            let name = record
                .text("cname")
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| format!("cat-{caid}"));
            Some(MappedRow::new(
                "categories",
                vec![
                    ("id", Datum::Integer(caid)),
                    ("name", Datum::Text(name)),
                    ("memo", Datum::OptionalText(record.text("memo"))),
                    ("created_at", Datum::Timestamp(stamp)),
                    ("updated_at", Datum::Timestamp(stamp)),
                ],
            ))
        }
        "groups" => {
            let gid = record.int("gid", 0);
            let name = record
                .text("gname")
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| format!("group-{gid}"));
            Some(MappedRow::new(
                "user_groups",
                vec![
                    ("id", Datum::Integer(gid)),
                    ("name", Datum::Text(name)),
                    ("memo", Datum::OptionalText(record.text("memo"))),
                    ("admin_user_id", Datum::Integer(record.int("adminuid", 0))),
                    ("parent_id", Datum::Integer(record.int("parent", 0))),
                    ("created_at", Datum::Timestamp(stamp)),
                    ("updated_at", Datum::Timestamp(stamp)),
                ],
            ))
        }
        "problem" => {
            let pid = record.int("pid", 0);
            let name = record
                .text("probname")
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| format!("problem-{pid}"));
            let filename = record
                .text("filename")
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| format!("p{pid}"));
            Some(MappedRow::new(
                "problems",
                vec![
                    ("id", Datum::Integer(pid)),
                    ("name", Datum::Text(name)),
                    ("filename", Datum::Text(filename)),
                    ("detail", Datum::OptionalText(record.text("detail"))),
                    ("read_force", Datum::Integer(record.int("readforce", 0))),
                    ("submittable", Datum::Bool(record.int("submitable", 1) != 0)),
                    ("last_ac_user_id", Datum::Integer(record.int("lastacid", 0))),
                    ("added_at", Datum::Integer(record.int("addtime", 0))),
                    ("author_id", Datum::Integer(record.int("addid", 1))),
                    ("data_count", Datum::Integer(record.int("datacnt", 0))),
                    ("submit_count", Datum::Integer(record.int("submitcnt", 0))),
                    ("accept_count", Datum::Integer(record.int("acceptcnt", 0))),
                    ("time_limit", Datum::Integer(record.int("timelimit", 1000))),
                    ("difficulty", Datum::Integer(record.int("difficulty", 0))),
                    (
                        "memory_limit",
                        Datum::OptionalInteger(record.int_or_null("memorylimit")),
                    ),
                    ("plugin", Datum::Integer(record.int("plugin", 1))),
                    ("group_id", Datum::Integer(record.int("group", 1))),
                    ("created_at", Datum::Timestamp(stamp)),
                    ("updated_at", Datum::Timestamp(stamp)),
                ],
            ))
        }
        "tag" => Some(MappedRow::new(
            "problem_tags",
            vec![
                ("id", Datum::Integer(record.int("tid", 0))),
                ("problem_id", Datum::Integer(record.int("pid", 0))),
                ("category_id", Datum::Integer(record.int("caid", 0))),
                ("created_at", Datum::Timestamp(stamp)),
                ("updated_at", Datum::Timestamp(stamp)),
            ],
        )),
        "comments" => Some(MappedRow::new(
            "comments",
            vec![
                ("id", Datum::Integer(record.int("cid", 0))),
                ("problem_id", Datum::Integer(record.int("pid", 0))),
                ("user_id", Datum::Integer(record.int("uid", 0))),
                ("detail", Datum::OptionalText(record.text("detail"))),
                ("posted_at", Datum::Integer(record.int("stime", 0))),
                ("show_code", Datum::Bool(record.int("showcode", 0) != 0)),
                ("created_at", Datum::Timestamp(stamp)),
                ("updated_at", Datum::Timestamp(stamp)),
            ],
        )),
        "submit" => Some(MappedRow::new(
            "submissions",
            vec![
                ("id", Datum::Integer(record.int("sid", 0))),
                ("problem_id", Datum::Integer(record.int("pid", 0))),
                ("user_id", Datum::Integer(record.int("uid", 0))),
                ("language", Datum::Integer(record.int("lang", 0))),
                ("result", Datum::OptionalText(record.text("result"))),
                ("score", Datum::Integer(record.int("score", 0))),
                ("memory", Datum::Integer(record.int("memory", 0))),
                ("accepted", Datum::Integer(record.int("accepted", 0))),
                ("submitted_at", Datum::Integer(record.int("subtime", 0))),
                ("ip", Datum::OptionalText(record.text("IP"))),
                ("runtime", Datum::Integer(record.int("runtime", 0))),
                ("source_path", Datum::OptionalText(record.text("srcname"))),
                ("created_at", Datum::Timestamp(stamp)),
                ("updated_at", Datum::Timestamp(stamp)),
            ],
        )),
        "compbase" => {
            let cbid = record.int("cbid", 0);
            let name = record
                .text("cname")
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| format!("series-{cbid}"));
            Some(MappedRow::new(
                "contest_series",
                vec![
                    ("id", Datum::Integer(cbid)),
                    ("name", Datum::Text(name)),
                    ("contains", Datum::OptionalText(record.text("contains"))),
                    ("owner_id", Datum::Integer(record.int("ouid", 0))),
                    ("created_at", Datum::Timestamp(stamp)),
                    ("updated_at", Datum::Timestamp(stamp)),
                ],
            ))
        }
        "comptime" => Some(MappedRow::new(
            "contest_rounds",
            vec![
                ("id", Datum::Integer(record.int("ctid", 0))),
                ("series_id", Datum::Integer(record.int("cbid", 0))),
                ("intro", Datum::OptionalText(record.text("intro"))),
                ("start_time", Datum::Integer(record.int("starttime", 0))),
                ("end_time", Datum::Integer(record.int("endtime", 0))),
                ("show_score", Datum::Integer(record.int("showscore", 0))),
                ("read_force", Datum::Integer(record.int("readforce", 0))),
                ("group_id", Datum::Integer(record.int("group", 1))),
                ("created_at", Datum::Timestamp(stamp)),
                ("updated_at", Datum::Timestamp(stamp)),
            ],
        )),
        "compscore" => Some(MappedRow::new(
            "contest_scores",
            vec![
                ("id", Datum::Integer(record.int("csid", 0))),
                ("round_id", Datum::Integer(record.int("ctid", 0))),
                ("user_id", Datum::Integer(record.int("uid", 0))),
                ("problem_id", Datum::Integer(record.int("pid", 0))),
                ("submitted_at", Datum::Integer(record.int("subtime", 0))),
                ("language", Datum::Integer(record.int("lang", 0))),
                ("score", Datum::Integer(record.int("score", 0))),
                ("result", Datum::OptionalText(record.text("result"))),
                ("memory", Datum::Integer(record.int("memory", 0))),
                ("runtime", Datum::Integer(record.int("runtime", 0))),
                ("created_at", Datum::Timestamp(stamp)),
                ("updated_at", Datum::Timestamp(stamp)),
            ],
        )),
        "page" => Some(MappedRow::new(
            "pages",
            vec![
                ("id", Datum::Integer(record.int("aid", 0))),
                ("user_id", Datum::Integer(record.int("uid", 0))),
                ("posted_at", Datum::Integer(record.int("time", 0))),
                ("edited_at", Datum::Integer(record.int("etime", 0))),
                ("title", Datum::Text(record.text("title").unwrap_or_default())),
                ("read_force", Datum::Integer(record.int("force", 0))),
                ("group_id", Datum::Integer(record.int("group", 0))),
                ("body", Datum::Text(record.text("text").unwrap_or_default())),
                ("created_at", Datum::Timestamp(stamp)),
                ("updated_at", Datum::Timestamp(stamp)),
            ],
        )),
        "mail" => Some(MappedRow::new(
            "mails",
            vec![
                ("id", Datum::Integer(record.int("mid", 0))),
                ("from_id", Datum::Integer(record.int("fromid", 0))),
                ("to_id", Datum::Integer(record.int("toid", 0))),
                ("sent_at", Datum::Integer(record.int("time", 0))),
                ("read", Datum::Bool(record.int("readed", 0) != 0)),
                ("title", Datum::Text(record.text("title").unwrap_or_default())),
                ("body", Datum::OptionalText(record.text("msg"))),
                ("created_at", Datum::Timestamp(stamp)),
                ("updated_at", Datum::Timestamp(stamp)),
            ],
        )),
        "settings" => {
            let ssid = record.int("ssid", 0);
            let name = record
                .text("name")
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| format!("s{ssid}"));
            Some(MappedRow::new(
                "settings",
                vec![
                    ("id", Datum::Integer(ssid)),
                    ("name", Datum::Text(name)),
                    ("value", Datum::OptionalText(record.text("value"))),
                    ("created_at", Datum::Timestamp(stamp)),
                    ("updated_at", Datum::Timestamp(stamp)),
                ],
            ))
        }
        "privilege" => Some(MappedRow::new(
            "privileges",
            vec![
                ("id", Datum::Integer(record.int("prid", 0))),
                ("user_id", Datum::Integer(record.int("uid", 0))),
                ("privilege", Datum::Integer(record.int("pri", 0))),
                ("enabled", Datum::Bool(record.int("def", 0) != 0)),
                ("created_at", Datum::Timestamp(stamp)),
                ("updated_at", Datum::Timestamp(stamp)),
            ],
        )),
        _ => None,
    }
}

struct Record<'a> {
    columns: &'a [String],
    values: &'a [SqlValue],
}

impl Record<'_> {
    fn get(&self, name: &str) -> Option<&SqlValue> {
        let index = self.columns.iter().position(|column| column == name)?;
        self.values.get(index)
    }

    fn int(&self, name: &str, default: i64) -> i64 {
        match self.get(name) {
            Some(SqlValue::Integer(value)) => *value,
            Some(SqlValue::Real(value)) => *value as i64,
            Some(SqlValue::Text(value)) => value.trim().parse().unwrap_or(default),
            Some(SqlValue::Null) | None => default,
        }
    }

    fn int_or_null(&self, name: &str) -> Option<i64> {
        match self.get(name) {
            Some(SqlValue::Integer(value)) => Some(*value),
            Some(SqlValue::Real(value)) => Some(*value as i64),
            Some(SqlValue::Text(value)) => value.trim().parse().ok(),
            Some(SqlValue::Null) | None => None,
        }
    }

    fn text(&self, name: &str) -> Option<String> {
        match self.get(name)? {
            SqlValue::Text(value) => Some(value.clone()),
            SqlValue::Integer(value) => Some(value.to_string()),
            SqlValue::Real(value) => Some(value.to_string()),
            SqlValue::Null => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum SqlValue {
    Null,
    Integer(i64),
    Real(f64),
    Text(String),
}

struct Insert {
    table: String,
    columns: Vec<String>,
    rows: Vec<Vec<SqlValue>>,
}

struct DumpParser<'a> {
    sql: &'a str,
    pos: usize,
}

impl<'a> DumpParser<'a> {
    fn new(sql: &'a str) -> Self {
        Self { sql, pos: 0 }
    }

    fn next_insert(&mut self) -> Result<Option<Insert>, ParseError> {
        const NEEDLE: &str = "INSERT INTO `";

        let Some(offset) = self.sql[self.pos..].find(NEEDLE) else {
            self.pos = self.sql.len();
            return Ok(None);
        };
        self.pos += offset + NEEDLE.len();

        let table = self.read_until(b'`')?;
        let table = String::from_utf8_lossy(table).into_owned();
        self.skip_ws();
        self.expect(b'(')?;
        let columns = self.parse_columns()?;
        self.skip_ws();
        self.expect_keyword(b"VALUES")?;

        let mut rows = Vec::new();
        loop {
            self.skip_ws();
            match self.peek() {
                Some(b'(') => {
                    rows.push(self.parse_row()?);
                    self.skip_ws();
                    match self.peek() {
                        Some(b',') => self.pos += 1,
                        Some(b';') => {
                            self.pos += 1;
                            break;
                        }
                        _ => return Err(self.err("VALUES 行之间缺少逗号或分号")),
                    }
                }
                Some(b';') => {
                    self.pos += 1;
                    break;
                }
                _ => return Err(self.err("VALUES 后缺少数据行")),
            }
        }

        Ok(Some(Insert { table, columns, rows }))
    }

    fn parse_columns(&mut self) -> Result<Vec<String>, ParseError> {
        let mut columns = Vec::new();
        loop {
            self.skip_ws();
            match self.peek() {
                Some(b')') => {
                    self.pos += 1;
                    return Ok(columns);
                }
                Some(b'`') => {
                    self.pos += 1;
                    let name = self.read_until(b'`')?;
                    columns.push(String::from_utf8_lossy(name).into_owned());
                }
                Some(_) => {
                    let start = self.pos;
                    while let Some(byte) = self.peek() {
                        if byte == b',' || byte == b')' {
                            break;
                        }
                        self.pos += 1;
                    }
                    columns.push(self.sql[start..self.pos].trim().to_owned());
                }
                None => return Err(self.err("列名列表未结束")),
            }

            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b')') => {
                    self.pos += 1;
                    return Ok(columns);
                }
                _ => return Err(self.err("列名之间缺少逗号")),
            }
        }
    }

    fn parse_row(&mut self) -> Result<Vec<SqlValue>, ParseError> {
        self.expect(b'(')?;
        let mut values = Vec::new();
        loop {
            values.push(self.parse_value()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b')') => {
                    self.pos += 1;
                    return Ok(values);
                }
                _ => return Err(self.err("行内值之间缺少逗号或右括号")),
            }
        }
    }

    fn parse_value(&mut self) -> Result<SqlValue, ParseError> {
        self.skip_ws();
        match self.peek() {
            None => Err(self.err("值缺失")),
            Some(b'\'') => {
                self.pos += 1;
                self.parse_quoted(b'\'')
            }
            Some(b'"') => {
                self.pos += 1;
                self.parse_quoted(b'"')
            }
            Some(_) => {
                if self.at_keyword(b"NULL") {
                    self.pos += 4;
                    return Ok(SqlValue::Null);
                }
                self.parse_number()
            }
        }
    }

    fn parse_quoted(&mut self, quote: u8) -> Result<SqlValue, ParseError> {
        let sql = self.sql;
        let bytes = sql.as_bytes();
        let mut text = Vec::new();

        loop {
            let Some(byte) = self.peek() else {
                return Err(self.err("字符串未闭合"));
            };

            if byte == b'\\' {
                self.pos += 1;
                let Some(escaped) = self.peek() else {
                    return Err(self.err("转义字符后缺少内容"));
                };
                self.pos += 1;
                text.push(match escaped {
                    b'n' => b'\n',
                    b'r' => b'\r',
                    b't' => b'\t',
                    b'0' => 0,
                    b'b' => 0x08,
                    b'Z' => 0x1a,
                    other => other,
                });
                continue;
            }

            if byte == quote {
                if bytes.get(self.pos + 1) == Some(&quote) {
                    text.push(quote);
                    self.pos += 2;
                    continue;
                }
                self.pos += 1;
                return String::from_utf8(text)
                    .map(SqlValue::Text)
                    .map_err(|_| self.err("字符串不是有效的 UTF-8"));
            }

            text.push(byte);
            self.pos += 1;
        }
    }

    fn parse_number(&mut self) -> Result<SqlValue, ParseError> {
        let start = self.pos;
        if matches!(self.peek(), Some(b'+' | b'-')) {
            self.pos += 1;
        }
        let digits_start = self.pos;
        while matches!(self.peek(), Some(byte) if byte.is_ascii_digit()) {
            self.pos += 1;
        }

        let mut is_float = false;
        if self.peek() == Some(b'.') {
            is_float = true;
            self.pos += 1;
            while matches!(self.peek(), Some(byte) if byte.is_ascii_digit()) {
                self.pos += 1;
            }
        }

        if matches!(self.peek(), Some(b'e' | b'E')) {
            is_float = true;
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            let exponent_start = self.pos;
            while matches!(self.peek(), Some(byte) if byte.is_ascii_digit()) {
                self.pos += 1;
            }
            if self.pos == exponent_start {
                return Err(self.err("指数缺少数字"));
            }
        }

        if self.pos == digits_start {
            return Err(self.err("无法识别的值"));
        }

        let raw = &self.sql[start..self.pos];
        if is_float {
            raw.parse::<f64>()
                .map(SqlValue::Real)
                .map_err(|_| self.err(format!("无法解析数字 `{raw}`")))
        } else {
            raw.parse::<i64>()
                .map(SqlValue::Integer)
                .map_err(|_| self.err(format!("无法解析整数 `{raw}`")))
        }
    }

    fn read_until(&mut self, end: u8) -> Result<&'a [u8], ParseError> {
        let sql = self.sql;
        let bytes = sql.as_bytes();
        let start = self.pos;
        let mut index = start;
        while index < bytes.len() {
            if bytes[index] == end {
                self.pos = index + 1;
                return Ok(&bytes[start..index]);
            }
            index += 1;
        }
        self.pos = index;
        Err(self.err(format!("缺少结束符 `{}`", end as char)))
    }

    fn expect(&mut self, byte: u8) -> Result<(), ParseError> {
        if self.peek() == Some(byte) {
            self.pos += 1;
            Ok(())
        } else {
            Err(self.err(format!("期望 `{}`", byte as char)))
        }
    }

    fn expect_keyword(&mut self, keyword: &[u8]) -> Result<(), ParseError> {
        let sql = self.sql;
        let bytes = sql.as_bytes();
        let end = self.pos + keyword.len();
        if end <= bytes.len() && bytes[self.pos..end].eq_ignore_ascii_case(keyword) {
            self.pos = end;
            Ok(())
        } else {
            Err(self.err(format!("期望 `{}`", String::from_utf8_lossy(keyword))))
        }
    }

    fn at_keyword(&self, keyword: &[u8]) -> bool {
        let bytes = self.sql.as_bytes();
        let end = self.pos + keyword.len();
        if end > bytes.len() || !bytes[self.pos..end].eq_ignore_ascii_case(keyword) {
            return false;
        }
        bytes
            .get(end)
            .is_none_or(|byte| !byte.is_ascii_alphanumeric() && *byte != b'_')
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(byte) if byte.is_ascii_whitespace()) {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.sql.as_bytes().get(self.pos).copied()
    }

    fn err(&self, message: impl Into<String>) -> ParseError {
        ParseError {
            position: self.pos,
            message: message.into(),
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[error("SQL 备份解析失败（字节偏移 {position}）：{message}")]
struct ParseError {
    position: usize,
    message: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context() -> ImportContext {
        ImportContext {
            password: "$2y$08$testhash".to_owned(),
            stamp: "2026-01-02T03:04:05Z".parse().expect("valid timestamp"),
            used_emails: HashSet::new(),
        }
    }

    fn parse(sql: &str) -> Vec<Insert> {
        let mut parser = DumpParser::new(sql);
        let mut inserts = Vec::new();
        while let Some(insert) = parser.next_insert().expect("dump parses") {
            inserts.push(insert);
        }
        inserts
    }

    fn column<'a>(row: &'a MappedRow, name: &str) -> &'a Datum {
        row.columns
            .iter()
            .find(|(column, _)| *column == name)
            .map(|(_, value)| value)
            .unwrap_or_else(|| panic!("column {name} is mapped"))
    }

    #[test]
    fn parses_escapes_nulls_and_multiple_rows() {
        let sql = r#"INSERT INTO `userinfo` (`uid`, `usr`, `memo`) VALUES
(1, 'root', NULL),
(2, 'o''brien', 'line1\nline2'),
(3, "double \"quoted\"", 'tab\there'),
(4, 'back\\slash', -12);
INSERT INTO `tag` (`tid`, `pid`, `caid`) VALUES (1, 2, 3), (4, 5, 6);"#;

        let inserts = parse(sql);
        assert_eq!(inserts.len(), 2);

        let first = &inserts[0];
        assert_eq!(first.table, "userinfo");
        assert_eq!(first.columns, vec!["uid", "usr", "memo"]);
        assert_eq!(first.rows.len(), 4);
        assert_eq!(
            first.rows[0],
            vec![SqlValue::Integer(1), SqlValue::Text("root".into()), SqlValue::Null]
        );
        assert_eq!(first.rows[1][1], SqlValue::Text("o'brien".into()));
        assert_eq!(first.rows[1][2], SqlValue::Text("line1\nline2".into()));
        assert_eq!(first.rows[2][1], SqlValue::Text("double \"quoted\"".into()));
        assert_eq!(first.rows[2][2], SqlValue::Text("tab\there".into()));
        assert_eq!(first.rows[3][1], SqlValue::Text("back\\slash".into()));
        assert_eq!(first.rows[3][2], SqlValue::Integer(-12));

        let second = &inserts[1];
        assert_eq!(second.table, "tag");
        assert_eq!(second.rows.len(), 2);
        assert_eq!(
            second.rows[1],
            vec![SqlValue::Integer(4), SqlValue::Integer(5), SqlValue::Integer(6)]
        );
    }

    #[test]
    fn maps_users_with_admin_passwords_and_unique_emails() {
        let sql = r#"INSERT INTO `userinfo` (`uid`, `usr`, `nickname`, `email`, `pwdhash`, `admin`, `gbelong`, `regtime`) VALUES
(1, 'root', 'Root', 'root@example.com', 'd41d8cd98f00b204e9800998ecf8427e', 0, 1, 1000),
(2, 'alice', '', 'root@example.com', 'abc', 1, 3, 2000),
(3, 'bob', 'Bob', '', 'def', 0, 1, 3000);"#;

        let insert = &parse(sql)[0];
        let mut context = context();
        let mapped: Vec<MappedRow> = insert
            .rows
            .iter()
            .map(|row| {
                let record = Record {
                    columns: &insert.columns,
                    values: row,
                };
                map_row("userinfo", &record, &mut context).expect("userinfo maps")
            })
            .collect();

        assert_eq!(mapped[0].table, "users");
        assert_eq!(column(&mapped[0], "id"), &Datum::Integer(1));
        assert_eq!(column(&mapped[0], "username"), &Datum::Text("root".into()));
        assert_eq!(column(&mapped[0], "name"), &Datum::Text("Root".into()));
        assert_eq!(column(&mapped[0], "password"), &Datum::Text(context.password.clone()));
        assert_eq!(
            column(&mapped[0], "legacy_password"),
            &Datum::OptionalText(Some("d41d8cd98f00b204e9800998ecf8427e".into()))
        );
        assert_eq!(column(&mapped[0], "is_admin"), &Datum::Bool(true));
        assert_eq!(column(&mapped[0], "registered_at"), &Datum::Integer(1000));
        assert_eq!(column(&mapped[0], "created_at"), &Datum::Timestamp(context.stamp));
        assert_eq!(column(&mapped[0], "updated_at"), &Datum::Timestamp(context.stamp));

        assert_eq!(column(&mapped[1], "email"), &Datum::Text("2-1-root@example.com".into()));
        assert_eq!(column(&mapped[1], "name"), &Datum::Text("alice".into()));
        assert_eq!(column(&mapped[1], "is_admin"), &Datum::Bool(true));

        assert_eq!(column(&mapped[2], "email"), &Datum::Text("bob@cogs.local".into()));
        assert_eq!(column(&mapped[2], "is_admin"), &Datum::Bool(false));
    }

    #[test]
    fn maps_problem_submission_and_other_tables() {
        let sql = r#"INSERT INTO `problem` (`pid`, `probname`, `filename`, `detail`, `submitable`, `addtime`, `addid`, `timelimit`, `memorylimit`, `plugin`, `group`) VALUES (7, 'A+B', 'aplusb', 'desc', 0, 123, 4, 2000, NULL, 2, 5);
INSERT INTO `problem` (`pid`) VALUES (8);
INSERT INTO `submit` (`sid`, `pid`, `uid`, `lang`, `result`, `score`, `memory`, `accepted`, `subtime`, `IP`, `runtime`, `srcname`) VALUES (11, 7, 2, 1, 'AAAA', 100, 512, 1, 1700000000, '127.0.0.1', 33, 'aplusb.cpp.1');
INSERT INTO `tag` (`tid`, `pid`, `caid`) VALUES (3, 7, 9);
INSERT INTO `privilege` (`prid`, `uid`, `pri`, `def`) VALUES (5, 2, 41, 0);
INSERT INTO `settings` (`ssid`, `name`, `value`) VALUES (9, 'style_pagesize', '30');
INSERT INTO `login` (`lid`, `uid`) VALUES (1, 2);"#;

        let inserts = parse(sql);
        let mut context = context();
        let mut mapped = Vec::new();
        for insert in &inserts {
            for row in &insert.rows {
                let record = Record {
                    columns: &insert.columns,
                    values: row,
                };
                mapped.push(map_row(&insert.table, &record, &mut context));
            }
        }

        let problem = mapped[0].as_ref().expect("problem maps");
        assert_eq!(problem.table, "problems");
        assert_eq!(column(problem, "name"), &Datum::Text("A+B".into()));
        assert_eq!(column(problem, "filename"), &Datum::Text("aplusb".into()));
        assert_eq!(column(problem, "detail"), &Datum::OptionalText(Some("desc".into())));
        assert_eq!(column(problem, "submittable"), &Datum::Bool(false));
        assert_eq!(column(problem, "added_at"), &Datum::Integer(123));
        assert_eq!(column(problem, "author_id"), &Datum::Integer(4));
        assert_eq!(column(problem, "time_limit"), &Datum::Integer(2000));
        assert_eq!(column(problem, "memory_limit"), &Datum::OptionalInteger(None));
        assert_eq!(column(problem, "plugin"), &Datum::Integer(2));
        assert_eq!(column(problem, "group_id"), &Datum::Integer(5));

        let defaults = mapped[1].as_ref().expect("problem defaults map");
        assert_eq!(column(defaults, "name"), &Datum::Text("problem-8".into()));
        assert_eq!(column(defaults, "filename"), &Datum::Text("p8".into()));
        assert_eq!(column(defaults, "submittable"), &Datum::Bool(true));
        assert_eq!(column(defaults, "author_id"), &Datum::Integer(1));
        assert_eq!(column(defaults, "time_limit"), &Datum::Integer(1000));
        assert_eq!(column(defaults, "plugin"), &Datum::Integer(1));
        assert_eq!(column(defaults, "group_id"), &Datum::Integer(1));

        let submission = mapped[2].as_ref().expect("submission maps");
        assert_eq!(submission.table, "submissions");
        assert_eq!(column(submission, "id"), &Datum::Integer(11));
        assert_eq!(column(submission, "result"), &Datum::OptionalText(Some("AAAA".into())));
        assert_eq!(column(submission, "submitted_at"), &Datum::Integer(1_700_000_000));
        assert_eq!(column(submission, "ip"), &Datum::OptionalText(Some("127.0.0.1".into())));
        assert_eq!(
            column(submission, "source_path"),
            &Datum::OptionalText(Some("aplusb.cpp.1".into()))
        );

        let tag = mapped[3].as_ref().expect("tag maps");
        assert_eq!(tag.table, "problem_tags");
        assert_eq!(column(tag, "problem_id"), &Datum::Integer(7));

        let privilege = mapped[4].as_ref().expect("privilege maps");
        assert_eq!(privilege.table, "privileges");
        assert_eq!(column(privilege, "enabled"), &Datum::Bool(false));

        let setting = mapped[5].as_ref().expect("setting maps");
        assert_eq!(setting.table, "settings");
        assert_eq!(column(setting, "value"), &Datum::OptionalText(Some("30".into())));

        assert!(mapped[6].is_none(), "login has no destination table");
    }
}
