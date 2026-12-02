//! Site copy kept in code so fresh installs and re-imports always show the current project story.

use laravel::model::{create, update};

use crate::models::Setting;

pub const TAGLINE: &str = "自豪地采用 Laravel Rust";

pub const ABOUT: &str = r#"
## COGS-RS

COGS（CmYkRgB123 Online Grading System）是 ByVoid 与 Kingfree 在 2008–2012 年打造的 OI 在线评测系统。

本仓库是一次面向当代工程实践的重构：保留原站的文件 IO 评测模型、权限位与赛事语义，用 **Laravel for Rust + Vue 3 / Inertia** 重写后端与界面，并补齐 Markdown、代码编辑器、繁简转换与自动化测试。

**自豪地采用 Laravel Rust。**

重构不是对原作的否定：它让一份受限于 LAMP / jQuery / Bootstrap 2 时代的系统，能在今天继续跑、继续读、继续改。
"#;

pub const HELP: &str = r#"
# COGS-RS 使用帮助

> 自豪地采用 **Laravel Rust**。本重构版仍在持续补齐与原站的差异，未经完整测试与对标，请勿直接用于重要比赛。

## 这是什么

COGS-RS 是 CmYkRgB123 Online Grading System 的现代重构：Rust 后端负责认证、权限、题库、比赛、评测队列；Vue 3 + Inertia 提供界面；评测仍是文件 IO（`filename.in` / `filename.out`）。

## 快速开始

1. 安装 Rust 1.99+、Node.js LTS、Python 3（评测 Python 提交用）、可选 g++/gcc/fpc。
2. `cargo run -- migrate`，可选 `cargo run -- cogs:import` 导入 2012 备份。
3. `npm install && npm run build`，然后 `cargo run` 与 `cargo run -- queue:work`。
4. 打开 http://127.0.0.1:8000。

## 角色与权限

权限位与原站一致：查看代码 21、修改题目 11、查看题目 12、查看数据 13、测试题目 14、修改页面 15、查看比赛 31、修改比赛 32、修改用户 41、查看用户 45、管理评测 61、修改权限 72、参数设置 99。管理员默认拥有全部权限。

## 评测

- 结果首行是逐点字母：A 通过、W 答案错误、T 超时、M 超内存、E 运行错误、R 缺输出、C 编译错误、D 缺数据/答案、N 无源码、P 部分分。
- 插件 0 使用题目目录的 checker（参数 input output answer）；1/4 分词比较；2 逐字节；3 checker + 提交答案。
- 多测试点 zip 答案与交互式评测尚未实现。

## 内容与界面

- 题面、页面、评论、信件使用 Markdown；历史 HTML 会自动识别并安全显示，旧站图片/链接会尽量改写。
- 代码提交使用 CodeMirror 6，源码查看使用 highlight.js；支持 C / C++ / Python / Pascal。
- 顶栏“简/繁”可在简体与繁体之间切换，偏好记录在浏览器（localStorage + cookie）。
- 支持浅色、深色、蓝色、经典主题；移动端使用抽屉导航。

## 数据与限制

- 2012 备份不含旧源码、测试数据、壁纸与比赛代码；老提交会显示“源码缺失”。
- 这是开发/教学向评测环境，不是生产级沙箱；不要提交不可信代码到公网实例。
- 未经完整测试与对标；已知差距见仓库 `docs/refactor-report.md`。
"#;

pub const INDEX: &str = r#"
欢迎来到 **COGS-RS**。这里保留原站的文件 IO 评测与赛事语义，界面与工程实现已经重写。

- 题库、比赛、记录、评论与页面均可在左侧导航进入。
- 题面与讨论支持 Markdown 与 LaTeX 公式。
- 顶栏可切换繁简与深浅色。
"#;

pub const BULLETIN: &str = r#"
**COGS-RS 重构版已上线。** 自豪地采用 Laravel Rust；目前仍在补齐与原站的差异，未经完整测试与对标。
"#;

pub const HEAD: &str = "**自豪地采用 Laravel Rust** — 文件 IO 评测、Markdown 题面、CodeMirror 提交、繁简切换。";

pub const TAIL: &str = "COGS-RS · 自豪地采用 Laravel Rust · 未经完整测试与对标";

const SITE_COPY: [(&str, &str); 6] = [
    ("global_about", ABOUT),
    ("global_help", HELP),
    ("global_index", INDEX),
    ("global_bulletin", BULLETIN),
    ("global_head", HEAD),
    ("global_tail", TAIL),
];

/// Upsert the settings rows used by the home page, help page and footer.
pub async fn apply() -> laravel::Result<()> {
    for (name, value) in SITE_COPY {
        if let Some(mut row) = Setting::query().filter(Setting::name.eq(name)).first().await? {
            update!(row { value: Some(value) }).await?;
        } else {
            create!(Setting {
                name,
                value: Some(value),
            })
            .await?;
        }
    }
    Ok(())
}
