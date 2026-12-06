# COGS 规格说明（Spec）
> 读者：接手本项目的产品/工程同学，以及直接改代码的 Agent；事实基线：COGS-RS 仓库当前工作树。
> 权威顺序：源码 > 本文 > `docs/upstream-*.md`（修复前的审计快照，行号会漂移，结论部分已过期）。行为变更必须同步本文；新增的"不做"写进 §1.2。

## 1. 目的与范围
### 1.1 是什么
COGS 是 kingfree/cogs（PHP 2.8.2.1，CmYkRgB123 Online Grading System）的现代重写：Laravel for Rust + Vue 3/Inertia + SQLite，保留原站领域模型、权限码、评测字母协议与**文件 IO** 评测模型，把 2012 年的数据搬到可维护的技术栈上。
目标：老数据（9.3 MB dump / 51,602 行）可读可查；新提交能真实编译执行并回写成绩；权限与赛事保密语义不倒退；UI 达到可交付水准。定位是**开发/内网级评测站**：单机、同进程/子进程评测，非分布式、非生产沙箱。
### 1.2 Non-goals（明确不做，验收豁免）
| 不做 | 证据 / 现状 |
| --- | --- |
| 多测试点 zip 答案 | language 3 仅支持单测试点纯文本，多点返回"需要 zip 提交，本版本未支持"（`jobs/grade_submission.rs:303-352`） |
| plugin -1 交互式 | 只有标签（`support::plugin_name`），无实现 |
| 生产级沙箱 | 同用户运行，无文件系统/系统调用隔离（§11） |
| 完整对标原站 | 无 testmode、无源码文件上传、无逐点 diff、无离线评测机调度、无 BBCode、无站点地图、无个人代码打包导出 |
| 分布式评测机 | 原站 HTTP grader 协议不移植；`graders` 表退化为本地 worker 心跳 |
| 服务端 i18n | 繁简转换在浏览器 DOM 层用 OpenCC 完成，未做服务端语言路由 / 多语言资源文件 |
| 用户图片入库 | 仅壁纸落 `public/wallpapers/{uid}.{ext}`（已 gitignore），DB 只存路径 |
| 第三方富文本/文件管理器 | 无 KindEditor、无 QuiXplorer；富文本统一 Markdown |
### 1.3 阅读路径
人类：§1 → §2 → §3 → §6 → §10（做什么、怎么跑、怎么验收）。Agent：§3 → §5 → §7 → §9 → §11 → §12（文件地图、权限、协议、禁区、检查清单）。

## 2. 技术栈与版本
| 层 | 组件 | 版本 |
| --- | --- | --- |
| 语言 | Rust，edition 2024，`rust-version = "1.99"` | 本机 rustc 1.100.0 |
| 框架 | `laravel-rust`（features: `database-sqlite`） | 0.1.4（`Cargo.lock`） |
| 数据库 | SQLite，`DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc` | 约 20 MB |
| 运行时 | tokio（fs/process/time）、serde_json、mimalloc、md-5、windows 0.61 | — |
| 前端 | Vue `^3.5.22` + `@inertiajs/vue3 ^3.8.0` | — |
| 构建 | Vite Plus（`vite` → `@voidzero-dev/vite-plus-core` 8.3.8001）、`laravel-vite-plugin` | — |
| 样式 | Tailwind v4（`@tailwindcss/vite ^4.3.3`）；`resources/css/app.css` 是唯一 token 源 | — |
| 编辑器 | CodeMirror 6（`codemirror` + `@codemirror/{state,view,commands,language,lang-cpp,lang-python,legacy-modes}` + `@lezer/highlight`） | — |
| 富文本/高亮 | markdown-it 15、DOMPurify 3.5、KaTeX 0.19（auto-render）、highlight.js 11.12 | — |
| Node | `^22.18.0 \|\| ^24.11.0 \|\| >=26.0.0` | 本机 v24.14.0 |

> ⚠️ `AGENTS.md` 顶部写 "Inertia + React" 是框架模板残留，实际是 **Vue 3**（`resources/js/app.ts` 用 `@inertiajs/vue3`）。不要新建 `.tsx`。

## 3. 目录地图与职责
| 路径 | 职责 |
| --- | --- |
| `src/app.rs` | `Application::configure()`：迁移、schema、session 认证、web/api/channels 路由、`/up`、Inertia 中间件 |
| `src/routes/{web,api,channels}.rs` | 路由表；**参数名即隐式绑定名**（`{contest_round}` 不能写 `{round}`） |
| `src/http/handlers/` | 13 个资源模块：home auth account admin categories comments contests groups mails pages problems submissions users |
| `src/http/middleware/handle_inertia_requests.rs` | 共享 props：`name/auth/unreadMail/unreadSent/privileges/canManage/contestLive/contestUpcoming/categories/tail/siteHead/wallpaper/userStyle/navbarDark/status` |
| `src/models/` | 模型 + 关系（工厂、policy 就近）；`submission.rs` 还放结果字母解析 |
| `src/policies/mod.rs` | `ProblemPolicy::{view,submit,update,view_data,view_code}`、`AdminPolicy`（多为 `is_admin` 兜底） |
| `src/jobs/` | `grade_submission`（主流程）、`sandbox`（资源限制）、`wsl`（WSL 后端）、`checker`（SPJ）、`compare`、`toolchain` |
| `src/console/` | `cogs:import`、`cogs:grade`、`cogs:grader`、`inspire`（每小时调度） |
| `src/support.rs` | 权限判定、分组递归、等级重算、settings、结果字母、XML 小工具。**跨模块工具唯一去处** |
| `src/testing.rs` | 测试 bootstrap：内存 SQLite + boot 钩子跑迁移 |
| `database/migrations/` | 11 个前向迁移（`0001_01_01_000000` … `000009`，其中两个共用 `000005`） |
| `resources/js/pages/` | Inertia 页面，按模块分目录（problems/ contests/ submissions/ users/ pages/ mail/ admin/ auth/） |
| `resources/js/components/` | `MarkdownEditor`、`MarkdownView`、`CodeEditor`、`CodeBlock`、`Gravatar`；`ui/` 下 17 个无依赖组件（Button/Card/PageHeader/Field/Input/Select/Textarea/Badge/DataTable/EmptyState/Alert/Dialog/Tabs/Dropdown/Pagination/Toast/Icon） |
| `resources/js/layouts/AppLayout.vue` | 侧栏（248/72 可折叠）+ 顶栏 + 移动抽屉 + Toast + 页面过渡 |
| `resources/js/lib/` | `markdown.ts`（渲染+净化+旧路径改写）、`result.ts`（字母→标签/色调）、`md5.ts`（Gravatar） |
| `resources/css/app.css` | 三层 token、亮/暗、blue/classic、组件类、`prefers-reduced-motion` |
| `tests/` | 36 个测试（另 3 个在 `src/console/import.rs`，§10.2） |
| `docs/` `scripts/` | 本文件、`ui-design.md`、`refactor-report.md`、`upstream-*.md`；`ensure-mails.mjs`（补表）、`fixtures/`（A+B 样例） |

四个必须知道的运行时目录：

| 路径 | 内容 | 谁写 |
| --- | --- | --- |
| `storage/app/problems/{filename}/` | 测试数据：任意 `X.in` + `X.out`/`X.ans`，可放 `checker.{exe,py,cmd,sh}` | 后台上传/手工放置 |
| `storage/app/private/source/{sid}.{ext}` | 提交源码（`COGS_SOURCE_DIR` 可覆盖根） | `submissions::store` |
| `storage/app/private/judge/{sid}/` | 评测工作目录（源码副本、`{filename}.in/.out`、`tmp/`）**不自动清理** | `grade_submission` |
| `storage/app/legacy/sql/cogs.sql` | 唯一被导入器读取的备份（9.3 MB，gitignore） | 人工放置 |

## 4. 领域模型
| 表 | 模型 | 关键字段 | 不变量 |
| --- | --- | --- | --- |
| `users` | `User` | `username`(unique)、`name`、`email`(unique)、`password`、`legacy_password`、`is_admin`、`read_force`、`accepted/submitted/grade`、`group_id`、`registered_at`、`user_style/navbar_dark/wallpaper` | 用户名 3–24 且 `[a-z0-9][a-z0-9_-]*` |
| `problems` | `Problem` | `name`(unique)、`filename`(unique)、`detail`(Markdown)、`read_force`、`submittable`、`time_limit`(ms)、`memory_limit`(MB 可空)、`difficulty`、`plugin`、`group_id`、`author_id`、`*_count` | 新题 `submittable=false`（仅 admin 置 true）；`filename` 决定数据目录 |
| `submissions` | `Submission` | `problem_id`、`user_id?`、`language`(0–4)、`result`、`score`、`runtime`(ms)、`memory`(KB)、`accepted`、`submitted_at`、`ip`、`source_path` | `result` 首行是逐点字母块 |
| `contest_series` | `ContestSeries` | `name`、`contains`（`101:102:103` 冒号串）、`owner_id` | `contains` 决定场次题目 |
| `contest_rounds` | `ContestRound` | `series_id`、`start_time/end_time`(unix 秒)、`show_score`、`read_force`、`group_id` | `status(now)` ∈ upcoming/running/ended |
| `contest_scores` | `ContestScore` | `round_id`、`user_id?`、`problem_id`、`score/result/runtime/memory/language` | UNIQUE(round,user,problem) |
| `pages` / `comments` | `Page` / `Comment` | 页面：`user_id/title/body/read_force/group_id`；评论：`problem_id?/page_id/parent_id/user_id?/detail/show_code` | 题目评论用 `problem_id`，页面评论用 `page_id` |
| `mails` | `Mail` | `from_id?`、`to_id?`、`sent_at`、`read`、`title`、`body` | 按**用户名**寻址 |
| `privileges` | `Privilege` | `user_id?`、`privilege`、`enabled` | UNIQUE(user,privilege)；只认 `enabled=true` |
| `user_groups` | `UserGroup` | `name`、`parent_id`、`admin_user_id` | `parent_id` 递归展开用于可见性 |
| `categories`/`problem_tags` | `Category`/`ProblemTag` | `name`；`problem_id`+`category_id` | UNIQUE(problem,category) |
| `settings` | `Setting` | `name`(unique)、`value` | `style_pagesize`、`style_ranksize` 控制分页/榜长 |
| `graders`/`login_logs` | `Grader`/`LoginLog` | `address/pid/last_heartbeat_at/last_error`；`user_id/ip/user_agent/logged_at` | grader `online()` = 15 秒内有心跳 |

不变量：①**保号**：保留原站主键（`pid/sid/uid/...`），外键是裸整数，无 DB 级外键约束；②**孤儿容忍**：`submissions.user_id`、`comments.*`、`privileges.user_id`、`mails.*`、`contest_scores.user_id` 均可空，用户删除后页面必须 200；③**可见性单调**：`read_force` 越小越公开，`0` 对游客可见；④时间统一 unix 秒（i32），`created_at/updated_at` 用框架 `Timestamp`。

## 5. 权限模型
### 5.1 权限码（`support::privilege_catalog()`，23 项；20 个 `PRI_*` 常量）
| 码 | 名称 | 本版落点 |
| --- | --- | --- |
| 0 | 普通用户 | 等价"已登录"，无独立判定 |
| 1 | 管理用户 | `need < 60` 全放行；`can_manage` = 任一 1–99 |
| 2 | 超级用户 | 全放行 |
| 11 / 12 | 修改题目 / 查看题目 | 建题、编辑他人题、切换 `submittable`（11 且 12）；列表编辑入口 |
| 13 | 查看数据 | 测试数据列表/上传/删除/下载（或作者） |
| 14 | 测试题目 | 重判他人提交 |
| 15 / 16 | 修改页面 / 查看页面 | 页面 CRUD；16 可越过页面分组限制 |
| 21 | 查看代码 | 任意提交源码 |
| 31 / 32 / 33 | 查看比赛 / 修改比赛 / 拥有比赛 | 绕过赛前隐藏、完整榜单、导出；系列与场次 CRUD；33 **仅目录** |
| 41 / 45 | 修改用户 / 查看用户 | 后台用户编辑删除、清理记录页；真实姓名/邮箱/IP、`?uid=` 登录日志 |
| 42 / 43 / 44 | 分类 / 生成等级 / 分组管理 | `/admin/categories`、`/admin/rank/recalculate`、`/admin/groups` |
| 51 / 52 | 发表评论 / 管理评论 | **仅目录**；评论只要求登录 |
| 61 | 管理评测 | `/admin/graders` 列表与启停 |
| 72 | 修改权限 | `/admin/privileges` |
| 99 | 参数设置 | `/admin/settings`、`/admin/backup` |
### 5.2 判定规则（`support::has_privilege`）
```
is_admin || codes.contains(2)                      -> true
need < 60 && codes.contains(1)                     -> true
codes.contains(need)                               -> true
can_manage = is_admin || codes.iter().any(1..100)  // 仅 /admin 入口与导航
```
取码：`support::privilege_codes(&user)` = `privileges` 中 `enabled=true` 的集合；业务侧统一 `support::can(&user, PRI_X).await?`。`is_admin` 仍是多条路径的硬通道（`policies/mod.rs`、`admin::index`、提交列表过滤）——**新增门控优先用权限码**。403 一律 `laravel::abort!(403)`，后台另有 `deny_unless`/`deny` 包装。
### 5.3 分组递归
`support::subgroup_ids` 用 BFS 展开 `user_groups.parent_id`（自己+子+孙），`group_allows(user, group_id)` 判断是否命中；用于题目/页面/场次的 `group_id` 与用户列表 `?gid=`。`group_id <= 0` 表示不限。

## 6. 路由与页面清单
注册 92 条 = `src/routes/web.rs` 88 条 get/post + web fallback + `/up` + `/api/version` + api fallback。"公开"= 无登录要求。

| 模块 | 路由 → handler / 页面 | 门控 |
| --- | --- | --- |
| 站点 | `GET /` home/Home.vue、`GET /help` help/Show.vue、`GET /home`→302 | 公开 |
| 认证 | `GET/POST /login`、`/register`、`/password/forgot`、`POST /password/reset`；`POST /logout` | 仅游客（`RedirectIfAuthenticated`）；注册需算术验证码 + `accept=1` + `limit_regallow`；登出为 POST（CSRF 保护） |
| 题目 | `GET /problems`、`/problems/random`、`/problems/{id}` | 公开（列表按 `read_force`；详情走 `ProblemPolicy::view` + 分组） |
| 题目 | `GET/POST /problems/import`、`GET /problems/{id}/export.xml`；`GET /problems/create`、`POST /problems` | 11；建题仅需登录（新题不可提交） |
| 题目 | `GET /problems/{problem}/edit`、`POST /problems/{problem}`；`POST …/toggle` | 作者或 11；切换需 11 且 12 |
| 题目 | `GET/POST /problems/{problem}/testdata`、`POST …/testdata/delete`、`GET …/testdata/download` | 作者或 13 |
| 题目 | `POST /problems/{problem}/comments`、`POST …/tags`、`POST …/submissions` | 登录；加标签需本题 AC 或 11 |
| 评论/提交 | `GET /comments`；`GET /submissions`、`GET /submissions/{submission}`；`POST /submissions/{submission}/rejudge` | 公开（受限题按 `read_force` 隐藏）；重判本人或 14 |
| 比赛 | `GET /contests`、`/contests/recent`、`GET /contests/{contest_round}` | 公开（`read_force`；详情再判 `group_id`、赛前隐藏） |
| 比赛 | `GET /contests/{contest_round}/export`；系列/场次 create/edit 及 POST | 已结束且 `show_score≠0` 或 31；CRUD 需 32 |
| 页面 | `GET /pages`、`GET /pages/{page}` | 公开（`read_force`；详情判分组，16 可越过） |
| 页面 | `/pages/create`、`POST /pages`、`/pages/{page}/edit`、`POST /pages/{page}`、`POST /pages/{page}/comments` | 15；评论只需登录 |
| 用户 | `GET /users`、`GET /users/{user}` | 公开（`gid/key/rank/order` 过滤） |
| 账户 | `GET/POST /settings`、`POST /settings/password`、`POST /settings/security` | 登录 |
| 后台用户 | `GET /admin/users/{user}/edit`、`POST /admin/users/{user}`、`POST …/delete` | 41 |
| 信件 | `GET /mail`、`POST /mail`、`GET /mail/{mail}` | 登录（收发各 50 条，无分页） |
| 后台 | `GET /admin`；`/admin/settings`(+POST)、`GET /admin/backup` | `can_manage`；99 |
| 后台 | `/admin/privileges`(+POST/delete)、`/admin/graders`(+POST/start/stop/delete)、`/admin/groups`(+assign/update)、`/admin/categories`(+POST/update/delete) | 72 / 61 / 44 / 42 |
| 后台 | `GET /admin/login-logs`；`/admin/clear-records`(GET/POST)；`POST /admin/rank/recalculate` | 本人或 45；41；43 |
### 6.1 源码可见性（`submissions::show`）
本人 ∨ 21 ∨ 该用户在本题评论勾过 `show_code` ∨ 访问者本题已 AC → 下发 `source`；读取失败回退 `storage/app/private/source/{sid}.{ext}`，仍失败则 `sourceMissing=true`（历史提交显示"源码未迁移/缺失"）。

## 7. 评测协议
### 7.1 生命周期
① `POST /problems/{id}/submissions` → 建 `submissions` 行（`result="Pending"`）→ 源码写 `{COGS_SOURCE_DIR}/{sid}.{ext}` → `submit_count+1`、`user.submitted+1` → 可选写 `contest_scores`（`Pending`）→ `GradeSubmission` 入队。② worker 取出 → `Judging` → 编译 → 逐点运行 → 回写 `result/score/runtime/memory/accepted`。③ `sync_contest_scores`：把 `submitted_at >= round.start_time` 的 `contest_scores` 行同步为本次结果。④ 首次 AC：`user.accepted+1`、`user.grade+3`、`problem.accept_count+1`、`last_ac_user_id`。
### 7.2 文件 IO（不可协商的契约）
| 项 | 约定 |
| --- | --- |
| 工作目录 | `storage/app/private/judge/{sid}/`，内部 `tmp/` 作 TEMP |
| 输入 | 每点写 `{problem.filename}.in`（程序从 cwd 相对读取） |
| 输出 | 程序必须写 `{problem.filename}.out`；缺失 → `R` |
| 测试点来源 | `storage/app/problems/{filename}/` 下每个 `X.in`，配 `X.out` 优先、否则 `X.ans` |
| 顺序 | 去掉 `{filename}` 前缀后的数字后缀升序（`10` 不排在 `2` 前） |
| 缺答案 / 缺目录 | 该点 `D`；整体 `D` + "未找到测试数据" |
### 7.3 逐点字母（原站 `func.php:212-252`）
| 字母 | 含义 | 产生条件 |
| --- | --- | --- |
| `A` / `W` | 答案正确 / 答案错误 | 比对或 checker 通过 / 失败 |
| `T` / `M` | 超时 / 超内存 | `run.timed_out`；`run.memory_exceeded`（仅 Windows Job Object 为真） |
| `E` / `R` | 运行时错误 / 没有输出文件 | 退出码非 0；正常退出但没有 `.out` |
| `C` / `N` / `D` | 编译错误 / 没有源代码 / 没有测试点数据 | 编译失败（首行只有 `C`）；`source_path` 缺失；该点无 `expected` |
| `P` | 部分得分 | **协议与前端有定义，评测端从不产生** |

存储格式：首行逐点字母（每 20 点换行），随后每点一行详情。
```
AWAAT
#1 AC 12ms 1KB
#2 WA 13ms
#3 AC 14ms
#4 AC 15ms
#5 TLE 16ms
```
解析端（`models/submission.rs`）兼容历史纯字母、20 点换行与旧文本（`Accepted 3/5`）。异常结果不带字母（`System Error`、`Answer Submission`），前端 `result.ts` 按文本兜底。
### 7.4 插件（`problems.plugin`）
| plugin | 名称 | 实现 |
| --- | --- | --- |
| -1 | 交互式 | 无 |
| 0 | 评测插件（SPJ） | 数据目录找 `checker.exe → .py → .cmd → .sh`，参数 `input output answer`，退出码 0 = AC；找不到/超时/启动失败 → 回退简单对比并在详情标注"回退简单对比" |
| 1 | 简单对比 | 按空白分词比较（忽略行尾、内部空白、换行差异） |
| 2 | 逐字节对比 | 仅归一化 CRLF 与末尾空白，内部空白必须一致 |
| 3 / 4 | 提交答案 + 插件 / 简单对比 | 仅 language 3；单测试点纯文本，比对分别走 0 与分词路径 |
### 7.5 分数与等级
本题得分 `score = passed * 100 / total`（整数除法，无部分分）；`accepted = (passed == total)`。用户等级（`support::recalculate_user`，原站公式）：`grade = Σ(难度+1)×最高分×0.02 + Σ(难度+1)×比赛得分×0.01`，`accepted` = 满分题数，`submitted` = 提交总数。触发：首次 AC 增量 `+3`；`POST /admin/rank/recalculate`（43）全量重算。**两套口径并存**，见 §10.5。
### 7.6 资源限制（`jobs/sandbox.rs`）
| 后端 | 时间 | 内存 | 结束方式 |
| --- | --- | --- | --- |
| Windows（默认） | `WaitForSingleObject(time_limit)` | Job Object `PROCESS_MEMORY` + 活跃进程 16 + `KILL_ON_JOB_CLOSE`，峰值从 Job Object 读 | `TerminateJobObject`，兜底 `TerminateProcess` + `taskkill /T` |
| 非 Windows | `try_wait` 轮询到 deadline | **不限制**（`memory_exceeded=false`、峰值 0） | `kill()` |
| WSL（`GRADER_BACKEND=wsl`） | `timeout --signal=KILL`（秒级） | `ulimit -v`（Python 例外） | 退出码 124/137 判 TLE |

子进程环境被裁剪（`minimal_env`）：`TEMP/TMP/TMPDIR` 指向工作目录 `tmp/`，只透传 `SYSTEMROOT/PATH/…`；Python 追加 `PYTHONHOME/PYTHONUTF8`。编译：`gcc -O2`、`g++ -O2 -std=c++17`、`fpc -O2`、Python 解释器，超时 20s。
### 7.7 队列与 worker
| 方式 | 命令 | 说明 |
| --- | --- | --- |
| 队列 | `cargo run -- queue:work` | `QUEUE_CONNECTION=database`，消费 `jobs` 表 |
| 本机 worker | `cargo run -- cogs:grader` | 轮询 `Pending`（400 ms），15 秒心跳写 `graders`；`--status/--install/--stop` |
| 同步调试 | `cargo run -- cogs:grade --source x.py --problem 1 --language 4` | `dispatch_sync`，直接打印结果 |

## 8. 内容与 UI 规范
### 8.1 Markdown（唯一富文本格式）
写入用 `MarkdownEditor.vue`（工具栏、Ctrl/Cmd+B/I/K、Tab 缩进、编辑/分栏/预览、隐藏 input），用于题目 `detail`、页面 `body`、比赛 `intro`；读取用 `MarkdownView.vue` → `renderMarkdown`/`renderLegacyHtml` + KaTeX auto-render（`$$`、`$`、`\(`、`\[`）。`lib/markdown.ts`：markdown-it（`html:false`、`linkify:true`、`breaks:true`）+ DOMPurify；`looksLikeHtml` 用标签白名单识别历史 HTML（先剥代码段防误判）；`renderLegacyHtml` 改写旧站路径（`/cogs/images`→`/images`、`problem.php?pid=N`→`/problems/N` 等）。规则：**新内容一律 Markdown**；历史 HTML 只净化、不改写、不转换。
### 8.2 代码输入与高亮
提交用 `CodeEditor.vue`（CodeMirror 6）：行号、括号匹配、自动缩进、Tab=4 空格、撤销/重做、当前行高亮、横向滚动、隐藏 input 供 Inertia 提交、`aria-labelledby/describedby/invalid`；语言 C/C++/Python/Pascal/plaintext（Pascal 走 legacy-modes）。展示用 `CodeBlock.vue`：highlight.js（c/cpp/delphi/plaintext/python）、语言标签、复制按钮（`aria-label` + 1.8s 状态）、CSS counter 行号、横向滚动。两者只消费 `--cogs-*`，切主题自动跟随。
### 8.3 设计 token（`resources/css/app.css`）
三层：primitive → semantic → component；组件只允许 `var(--cogs-*)` 或语义工具类，**禁止写死 hex**。

| 组 | token |
| --- | --- |
| 面 | `--cogs-bg` `--cogs-surface` `--cogs-surface-2` `--cogs-surface-3` `--cogs-line` `--cogs-line-strong` |
| 文本 | `--cogs-ink` `--cogs-muted` `--cogs-faint` |
| 强调 | `--cogs-accent` `--cogs-accent-hover` `--cogs-accent-soft` `--cogs-accent-line` `--cogs-on-accent` `--cogs-focus` |
| 状态 | `--cogs-success` / `--cogs-warn` / `--cogs-danger` / `--cogs-info`（各带 `-soft`/`-line`）、`--cogs-on-danger` |
| 动效 | `--cogs-duration-fast` 120ms、`--cogs-duration` 160ms、`--cogs-duration-slow` 200ms、`--cogs-duration-press` 90ms、缓动 `cubic-bezier(.2,.8,.2,1)` |

主题：`html[data-style]` ∈ `teal`（默认）/`dark`（覆盖全部语义色 + `color-scheme:dark`）/`blue`/`classic`（只换强调色）。服务端 `user_style` 权威，本机偏好存 `localStorage["cogs.theme"]`，侧栏折叠存 `localStorage["cogs.sidebar"]`。
### 8.4 动效与可访问性
只动 `opacity/transform/颜色`；页面过渡进入 160ms、退出 120ms（key = `page.url`）；不做滚动揭示、视差、自动轮播、无限脉冲。`prefers-reduced-motion: reduce` 下过渡归零、位移置 none、内容不隐藏。焦点环 `2px solid var(--cogs-focus)` + `outline-offset: 2px` 永不移除；`.cogs-skip` 是第一个 Tab 位。组件契约：Dialog 焦点陷阱/归还、Tabs 方向键 + Home/End、Dropdown Esc/上下键、DataTable `aria-sort` + `scope="col"` + `.data-table-wrap` 横向滚动、Toast `role="status" aria-live="polite"`（4000ms）、icon-only 按钮必须 `aria-label`。断点：`<640` 单列、`640–767` 两列表单、`768–1023` 抽屉、`≥1024` 侧栏 248px（折叠 72px）、内容最大 1320px；**任何断点不得页面横向滚动**。
### 8.5 繁简转换
已接入 `opencc-js`：`resources/js/lib/chinese.ts` 提供 cn↔tw 转换、`localStorage['cogs.locale']` + cookie `cogs_locale` + `<html lang>` 记录；AppLayout 顶栏“简/繁”切换，MutationObserver 在 Inertia 换页后对新文本重新应用；代码块、CodeMirror、输入框与 `[data-no-i18n]` 不转换。原文通过 WeakMap 保存，避免简→繁→简漂移。转换在浏览器 DOM 层完成，不是服务端 i18n。

## 9. 数据迁移（`cogs:import`）
### 9.1 输入 / 输出 / 机制
输入 `storage/app/legacy/sql/cogs.sql`（phpMyAdmin MySQL dump，9.3 MB）。`src/console/import.rs` 内解析：单/双引号、反斜杠转义、双写引号、`NULL`、多行 `VALUES`。输出 14 张业务表：**先清空再插入**，单事务，按 500 行一批 `insert`。密码统一 `bcrypt("cogs")`，原 MD5 存 `legacy_password`（登录比对成功后自动升级 bcrypt）；`uid==1` 强制 `is_admin`；重复邮箱加 `{uid}-{n}-` 后缀；缺邮箱生成 `{username}@cogs.local`；`registered_at = regtime`。实测 **51,602 行 / 2.14s**（`docs/refactor-report.md` §5）。
### 9.2 表映射与行数

原表→新表映射见 `docs/upstream-schema.md` §1；实测行数（users 424 / problems 1,075 / submissions 41,721 / problem_tags 1,582 / comments 706 / contest_scores 5,348 / contest_rounds 170 / contest_series 155 / pages 25 / mails 249 / categories 76 / user_groups 20 / privileges 19 / settings 32）见 `docs/refactor-report.md` §5。

### 9.3 丢失项（验收必须登记）
| 丢失 | 原因 |
| --- | --- |
| `login` 全表（登录历史） | 不在导入白名单；`login_logs.version` 字段也无对应 |
| `grader` 全表（旧评测机配置） | 架构改为本地 worker，只存本机心跳 |
| `reply` 死表 | 全仓无引用，不迁移 |
| 旧源码/测试数据/壁纸/比赛代码目录 | 2012 备份只有 SQL；`srcname` 仅存文件名，读不到 → 显示"源码缺失" |
| `comments.aid`（页面评论关联） | 原站建表语句无该列；映射为 `page_id` 但数据缺失 |
### 9.4 硬规则
①**禁止新增 Python 脚本或从应用里调 Python 做数据/工具工作**：导入与命令行工具用 Rust，运维小工具用 `scripts/*.mjs`（Node）。②迁移只前向：不改已有迁移，新增 `0001_01_01_0000NN_*.rs`，并用 `has_table/has_column` 守卫保证可重入。③导入会清空业务表——重跑前先 `GET /admin/backup` 或拷 `storage/app/database.sqlite`。

## 10. 测试与验收
### 10.1 命令
| 目的 | 命令 |
| --- | --- |
| Rust 测试 | `cargo test`（全部内存 SQLite，`src/testing.rs` 在 boot 钩子跑迁移）；单测过滤 `cargo test grading` |
| 前端类型 / 构建 | `bun run types:check`（`vue-tsc --noEmit`）；`bun run build`；SSR：`bun run build:ssr` |
| Lint/格式 | `cargo clippy --all-targets`、`cargo fmt`、`bun run check` / `bun run check:fix` |
| 开发 | `bun run dev`（server + queue + vite 三进程） |
| CI 等价 | `.github/workflows/ci.yml`：`cargo fmt --check` → `clippy -D warnings` → `cargo test`；`bun install --frozen-lockfile` → `types:check` → `check` → `build` |
| 性能基准 | `cargo bench --bench perf`（`benches/perf.rs`，`harness = false`） |
| 发布 | `.github/workflows/release.yml`：`v*` 标签或 `workflow_dispatch` 触发 → `bun install --frozen-lockfile` + `bun run build` + `cargo build --release --locked` → 打包 Linux 发行包（含 sha256）并创建 GitHub Release |
### 10.2 39 个测试（代码内可数）
| 文件 | 数量 | 覆盖 |
| --- | --- | --- |
| `tests/welcome.rs` | 1 | 首页 200 |
| `tests/api.rs` | 1 | `/api/version` 返回框架版本 |
| `tests/cogs_features.rs` | 3 | 语言 ID 0/1/2/4、插件名与权限标签、公共页渲染 |
| `tests/cogs_regressions.rs` | 4 | 已删用户的评论不 500、`{contest_round}` 绑定、孤儿权限、登录后 9 条路径（含 7 条后台）可达 |
| `tests/cogs_security.rs` | 7 | 验证码、孤儿源码 GC 不动 `submissions`、权限码进后台/99 拒绝、受限题目出公共列表、全量重算、编辑用户、赛前隐藏题目（`hidden=true`） |
| `tests/grading.rs` | 5 | 结果解析兼容（普通 `#[test]`）、逐点 `AWAEA`/60 分、plugin 2 vs 1、plugin 0 checker + 回退、language 3 单点答案 + 多点"需要 zip" |
| `tests/cogs_units.rs` | 7 | 纯函数：权限判定规则、id 列表与测试数据名安全解析、settings 夹取、XML 工具、旧口令答案匹配、语言/插件/难度标签、结果字母解析（两种格式） |
| `tests/cogs_http.rs` | 8 | HTTP 行为：公开页可达、私有页与未知路由关闭、`read_force` 门控、题目 XML 导出/导入往返与重复导入拒绝、提交入库并入队、信件仅收发双方可见、已结束比赛出榜与导出、页面 `read_force` 隐藏 |
| `src/console/import.rs` | 3 | dump 转义/NULL/多行、用户映射与唯一邮箱、其余表映射（含 `login` 不映射） |

注意：评测测试串行（`GRADING_LOCK`）、强制 `GRADER_BACKEND=native`、临时目录用 `Cleanup` 兜底；源码清理测试用 `COGS_SOURCE_DIR` 指临时目录，**绝不要指向 `storage/app/private`**。
### 10.3 真实数据冒烟
```powershell
cargo run -- migrate
cargo run -- cogs:import        # 需要 storage/app/legacy/sql/cogs.sql
bun run build
cargo run                        # http://127.0.0.1:8000
cargo run -- queue:work          # 另一个终端
```
验收口径（`docs/refactor-report.md` §9）：1075 题 / 41,721 提交 / 170 场比赛 / 5,348 条成绩 / 424 用户；43 条主要路由 200 且无 500；Python 提交 `aplusb` 得 `AA`、100 分、AC 并回写用户与题目成绩；提交详情展示源码、行号、高亮、复制按钮。
### 10.4 视觉验收
浏览器走查至少覆盖 1440×900 亮/暗、1024×768、768×1024、390×844，走查移动抽屉、Tab 键盘路径、`prefers-reduced-motion`、繁简切换；不得出现横向滚动或控制台错误。截图不入库（避免包含真实用户名）。
### 10.5 已知坑（改之前先读）
1. **等级两套口径**：首次 AC `grade += 3`（`grade_submission.rs:57-85`），全量重算用原站公式覆盖（`support.rs:159-216`）；展示值取决于最后一次是"提交"还是"重算"。
2. **比赛成绩同步不看结束时间**：`sync_contest_scores` 只判 `submitted_at >= start_time`，赛后重判仍会改已结束场次成绩。
3. **比赛列表不按分组过滤**（只 `read_force`），详情才判 `group_id` —— 场次名/时间会先露出。
4. **题目按分类筛选不叠加 `read_force`**（`problems.rs:26-39`，与原站同样偏差）。
5. **`P`（部分分）从不产生**；支持多测试点部分给分需同时改字母生成与分数公式。
6. **非 Windows / WSL 后端内存列恒 0**、`MLE` 永不触发；MLE 验收只能在 Windows 做。
7. **`storage/app/private/judge/{sid}` 不清理**（本机已累积 11 个历史目录），长期运行需外部清理或后续加 GC。
8. **导入用户共享初始口令 `cogs`**；后台"重置密码"也重置为 `cogs`。上线前必须强制改密或改造。
9. **导入的 `privilege.def=0` 映射成 `enabled=false`**，而鉴权只认 `enabled=true` → 老权限默认全部停用，需在 `/admin/privileges` 重新启用（原站 `def` 不参与鉴权）。
10. **昵称长度不一致**：注册 2–20 字符，设置页/后台 `max_length(16)` → 18 字昵称保存会 422。
11. **异常结果不带协议字母**（`System Error`、`Answer Submission`），前端按文本兜底，别假设首行一定是字母。
12. **登录/注册/发信无速率限制**（无 throttle 中间件），验证码是会话内算术题，只能挡最朴素脚本。
13. `docs/upstream-parity.md`、`docs/upstream-schema.md` 是**修复前快照**："权限位未生效""clear-records 清空提交""结果串丢失""无分组可见性"等结论**已修复**，不要按它们改代码。

## 11. 安全与隐私
| 面 | 现状 | 结论 |
| --- | --- | --- |
| 认证 | session（`SESSION_DRIVER=database`）；密码 bcrypt（`BCRYPT_ROUNDS`：`.env.example` 12、本机 `.env` 8）；兼容旧 MD5 并在登录时升级 | 可接受；老口令强度取决于原站 |
| 注册 | 服务端算术验证码（答案存 session）、`accept=1` 强制、`limit_regallow` 开关、用户名/昵称/邮箱/真实姓名长度与字符集 | 已闭合原站"绕过协议/无验证码"漏洞 |
| CSRF | web 路由默认 `PreventRequestForgery`；404 fallback 显式豁免（避免未匹配路由返回 419） | 正常 |
| 速率 | **无**登录/注册/发信限流 | 已知风险，公网部署前必须加 |
| 上传 | 测试数据只允许 `.in/.out/.ans` 且文件名白名单（禁 `..`、禁路径分隔）；壁纸只允许 png/jpg/jpeg/gif/webp，落 `public/wallpapers/{uid}.{ext}`（gitignore） | 无用户图片入库/入仓 |
| 沙箱 | 同用户进程 + 时间/内存/进程数限制，**无文件系统与系统调用隔离**；WSL 后端用 `timeout` + `ulimit -v` | 仅开发/内网；不要暴露给不可信公网用户 |
| 隐私 | `real_name`、邮箱、IP、登录日志按 45 或本人门控；提交 IP 仅 45 可见 | 前端 `canViewUser` 必须与后端同源，别只藏 UI |
| 备份 | `GET /admin/backup`（99）直接下发 `storage/app/database.sqlite` | 含全部邮箱与源码路径，等同全库泄露，权限必须收紧 |
| 测试隔离 | `COGS_SOURCE_DIR` 指临时目录；`GRADER_BACKEND=native` 强制不走 WSL | 测试不得写真实 `storage/` |

## 12. Agent 快速开始
### 12.1 五条命令
```powershell
bun install
cargo run -- migrate
cargo run -- cogs:import          # 可选：仅当 storage/app/legacy/sql/cogs.sql 存在
bun run build; bun run dev         # 或分开 cargo run / cargo run -- queue:work
cargo test; bun run types:check    # 提交前必跑
```
### 12.2 改代码前必读（按顺序）
① `AGENTS.md`（约定，注意 React 描述已过期）+ 本文 §3 §5 §12.3。② 要改的 handler 与对应 `resources/js/pages/**` 页面（props 名必须对齐，Inertia 不跨语言类型检查）。③ `src/support.rs`（权限/设置/字母/分组先看有没有现成函数）。④ `src/models/*.rs`（字段与 `Option` 关系，别凭 SQL 猜）。⑤ `.agents/skills/{writing-laravel-rust-apps,database-and-models,auth-and-authorization,validation-and-input,queues-and-workflows,inertia-frontend,testing-laravel-rust-apps}/SKILL.md`——框架 API 必须查版本匹配文档，禁止按 PHP Laravel 或其它 Rust 框架猜。
### 12.3 编辑边界
| 可以 | 不可以 |
| --- | --- |
| 新增 handler / 页面 / 迁移 / 测试 | 改已有迁移文件（只能新增前向迁移） |
| 用 `support::{can,group_allows,subgroup_ids,recalculate_user}` 做门控 | 只判 `user.is_admin` 就以为安全 |
| 用 `var(--cogs-*)` / 语义类 | 写死 hex、`bg-[#...]`、引入第二个 UI 库 |
| 用 `MarkdownEditor`/`MarkdownView`/`CodeEditor`/`CodeBlock` | 新增 `HtmlEditor`/`KatexHtml`/tiptap，或 `v-html` 直出未净化内容 |
| 用 `scripts/*.mjs` 做运维工具 | 新增 `.py`，或在应用里 `Command::new("python")` 跑工具 |
| 用 `DataTable`/`Card`/`Button` 等 17 个组件 | 每页自己发明表格/按钮样式 |
### 12.4 提交前检查清单
- [ ] `cargo test` 全绿（含新增测试）；`cargo fmt`；`cargo clippy --all-targets` 无新警告。
- [ ] `bun run types:check` 0 错误；`bun run build` 成功；`bun run check` 通过。
- [ ] props 键名与 Rust `props!` 一致；路由参数名与隐式绑定名一致（如 `{contest_round}`）。
- [ ] 权限点在**服务端**判定（不只是 UI 隐藏），且用权限码。
- [ ] 富文本仍走 Markdown 管线；历史 HTML 只净化不改写。
- [ ] 未引入 Python、未引入新 UI 依赖、未写死颜色。
- [ ] 移动端 390px 无横向滚动；`prefers-reduced-motion` 内容不丢；焦点可见。
- [ ] 行为变更同步本文（尤其 §6 路由表、§7 协议、§10.5 已知坑）。
### 12.5 高频误区

- “结果串就是文本” → 首行是机器协议（逐点字母，20 点换行），第二行起才是人类可读详情。
- “测试数据随便放” → 必须 `storage/app/problems/{filename}/X.in` + `X.out`/`X.ans`，`X` 的数字后缀决定顺序，文件名须过 `safe_testdata_name`。
- “内存限制测一下” → 非 Windows 后端不生效，别在 Linux/WSL 上写断言。
