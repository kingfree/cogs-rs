# COGS 重构报告

> 对象：COGS-RS 仓库（Laravel for Rust + Vue 3/Inertia 重构版）
> 对标：kingfree/cogs（PHP 2.8.2.1，CmYkRgB123 Online Grading System）
> 日期：2026-12-02

## 1. 结论

本轮完成了三件事：

1. **行为对标与补齐**：逐文件对照原站 68 个 PHP 入口，形成 330 行差距矩阵（已对齐 23 / 部分 73 / 缺失 19 / 有意不移植 5），并落地权限位、分组可见性、赛事保密、注册校验、清理语义、评测字母协议、积分公式等关键差距。
2. **UI 现代化**：建立 Modern Editorial Console 设计系统（三层 token、17 个无依赖组件、浅色/深色/blue/classic 主题、可访问性与 reduced-motion），重构全部业务页面与全局布局，接入页面过渡与控件动效。
3. **工程收敛**：数据导入从 Python 脚本改为 Rust；富文本统一为 Markdown；代码提交/展示接入 CodeMirror 6 与 highlight.js；测试从 5 个扩展到 24 个并通过。

## 2. 基线问题与修复

| 问题 | 根因 | 修复 |
| --- | --- | --- |
| `cargo test` 全部失败 | 框架 `refresh_database` 在 Windows 上把绝对 SQLite 路径转 URL，盘符冒号被当成端口 | 测试改用内存 SQLite，`DB_MAX_CONNECTIONS=1`，在 `booted` 钩子跑迁移（`src/testing.rs`、`src/config/database.rs`） |
| `GET /problems/{id}` 500 | `Comment::user` 为非可选关系，历史评论作者已删除 | 评论/提交/权限/信件/赛事成绩的外键改为 `Option`（`src/models/*`） |
| `GET /comments` 500 | `Comment::problem` 同上，存在孤儿评论 | 同上 |
| `GET /contests/{id}` 500 | 路由参数名 `{round}` 与隐式绑定名 `contest_round` 不一致 | 路由参数改为 `{contest_round}` |
| `GET /admin/privileges` 500 | `Privilege::user` 指向已删除用户 | 关系改可选 |
| 清空记录会删除全部提交 | 把原站“孤儿源码 GC”误实现成 `DELETE FROM submissions` | 改为只清理无对应提交的源码文件，保留数据 |

## 3. 对标方法与差距矩阵

- 原站源码：`<upstream>/cogs-master`（PHP 68 个入口 + `docs/cojs.sql`）。
- 矩阵：`docs/upstream-parity.md`（逐模块、逐行为，带 文件:行号 证据与优先级）。
- 数据库映射：`docs/upstream-schema.md`（17 表逐字段、索引差异、迁移丢失项、settings 33 键、权限码表）。

## 4. 后端行为补齐

### 4.1 权限与可见性

- 新增 `support::privilege_codes/can`，按原站规则实现：`超级用户` 全放行；`管理用户` 对 `<60` 的权限放行；其余按权限码。
- 管理后台、题目编辑/数据、页面编辑、比赛管理、分组/分类、用户编辑、登录日志、权限管理全部改为权限码判定，不再只认 `is_admin`。
- 新增 `support::subgroup_ids/group_allows`，复刻 `getsubgroup` 递归，用于题目/页面/比赛的开放分组。
- 未登录用户只能看到 `read_force <= 0` 的题目；比赛开始前只显示场次外壳，不下发题目与榜单；赛中只返回本人成绩，赛后或有 `查看比赛` 权限才出完整榜单。
- 历史孤儿行（提交/评论/信件/权限/赛事成绩）通过可选关系容忍，不再 500。

### 4.2 认证与用户

- 注册增加服务端算术验证码（答案存 session）、协议 `accept` 强制校验、用户名字符集/长度、昵称/真实姓名/提示问题长度；移除“任意用户输入 cogs 即可登录”的绕过，仅保留导入用户的 bcrypt(cogs) 与旧 MD5 升级。
- 新增修改密码、修改找回提示（`/settings/password`、`/settings/security`），校验当前密码。
- 用户列表支持 `gid`（含子组）、`key`、`rank`、`order`；详情新增已解决题目、最近比赛成绩、`canViewUser`（真实姓名/IP 门控）、`registered_at`。
- 新增后台用户编辑/删除（`/admin/users/{user}/edit`），支持改昵称/邮箱/真实姓名/简介/阅读权限/分组、重置密码。
- 登录日志支持本人查看与 `?uid=` 过滤（`查看用户` 可看他人）。

### 4.3 题目与分类

- 题目表单补 `group_id`、`data_count`、分类多选；保存时同步 `problem_tags`。
- 已 AC 的选手可为题目添加分类（`POST /problems/{id}/tags`），自动复用/创建分类，对应原站 `addcate`。
- 题目列表补 `pid`/`plugin` 排序、匿名可见性对齐原站，编辑入口按权限显示。
- 测试数据权限从 admin 改为 `查看数据` 或作者；源码读取在路径失效时回退到 `storage/app/private/source/{sid}.{ext}`，并在缺失时明确提示“源码未迁移/缺失”。

### 4.4 比赛

- 比赛提交必须来自比赛页并携带 `contest_id`：校验场次存在、进行中、题目属于该系列、阅读权限与分组；不再把任意进行中比赛自动写入成绩。
- 榜单赛中只返回本人记录，赛后/特权可见完整榜单；导出要求已结束或 `查看比赛` 权限。
- 比赛管理改权限位 32；列表按 `read_force` 过滤。

### 4.5 评测

- 逐点结果改为原站字母协议：`A/W/T/M/E/R/C/D/N/P`（每 20 点换行），第二行起保留人类可读详情；历史纯字母与旧文本均可解析（`src/models/submission.rs`）。
- 插件：0 使用题目目录 checker（input/output/answer，退出码 0=AC，缺失回退简单对比）；1/4 分词；2 逐字节；3 checker+提交答案；语言 3 单测试点允许纯文本答案，多点明确提示需 zip（未支持）。
- 用户等级改为原站公式：`Σ(难度+1)×最高分×0.02 + Σ(难度+1)×比赛得分×0.01`，AC 后重算；新增 `POST /admin/rank/recalculate` 批量重算。
- 代码可见性：本人、`查看代码`、评论 `show_code`、同题 AC 互看；重判本人或 `测试题目` 权限；IP/真实姓名按 `查看用户` 控制（UI 层）。

### 4.6 数据与运维

- 新增 `registered_at`、索引与唯一约束（contest_scores、problem_tags、privileges、submissions、comments、mails、contest_rounds）。
- 新增数据库备份下载（`GET /admin/backup`，权限 99）。
- 清空记录改为孤儿源码 GC，并显示待清理文件列表。

## 5. 数据迁移改为 Rust

原实现是 `scripts/import_dump.py`（Python + bcrypt + SQLite）。本轮在 `src/console/import.rs` 用纯 Rust 重写：

- 解析 phpMyAdmin MySQL dump：`INSERT INTO \`table\` (cols) VALUES (...)`，支持单/双引号、反斜杠转义、双写引号、NULL、多行 VALUES。
- 14 张业务表映射、保原 id、业务时间戳；`uid == 1` 管理员；重复邮箱生成 `{uid}-{n}-` 后缀；`password = bcrypt("cogs")`，`legacy_password` 保留原 MD5；`registered_at = regtime`。
- 事务内先清业务表，再按 500 行一批插入。本地 9.3 MB dump、51,602 行，实测 **2.14s**。
- 行数核对：users 424、problems 1075、submissions 41,721、problem_tags 1,582、comments 706、contest_scores 5,348、contest_rounds 170、contest_series 155、pages 25、mails 249、categories 76、user_groups 20、privileges 19、settings 32。
- 删除 `scripts/*.py` 共 17 个（含迁移、inspect/check/fixtures 辅助脚本）与 `__pycache__`；项目内不再有 Python 依赖。README 的运行说明同步改为 `cargo run -- cogs:import`。
- 解析器带 3 个 Rust 单测（转义/NULL/多行、用户映射与唯一邮箱、题目/提交等表映射）。
- 未迁移（原备份本身没有）：login 历史、grader 配置、reply 死表、旧源码/测试数据/壁纸/比赛代码、comments.aid。

## 6. 富文本统一为 Markdown

- 新增 `resources/js/lib/markdown.ts`：`renderMarkdown`（markdown-it，`html:false/linkify/breaks`）+ DOMPurify 净化；`renderLegacyHtml` 对历史 HTML 净化并改写旧站路径（`/cogs/images` → `/images`、`/cogs/problem/problem.php?pid=N` → `/problems/N` 等）；`looksLikeHtml` 自动识别历史 HTML，代码段内标签不误判。
- 新增 `MarkdownView.vue`（渲染 + KaTeX auto-render）与 `MarkdownEditor.vue`（工具栏、Ctrl/Cmd+B/I/K、Tab 缩进、编辑/分栏/预览、隐藏 input 提交、字符数）。
- 替换页面：题目编辑（detail）、页面编辑（body）、比赛场次编辑（intro）改用 MarkdownEditor；首页公告、帮助、题面、评论、页面正文、信件正文、比赛说明、注册协议改用 MarkdownView。
- 删除 `HtmlEditor.vue`、`KatexHtml.vue` 与 `@tiptap/*` 3 个依赖（连同传递依赖共 49 个包）；构建产物已确认无 tiptap/prosemirror/HtmlEditor/KatexHtml。
- 历史 HTML 不自动改写：显示端始终按 HTML 正确渲染，编辑时保留原文（避免误伤复杂表格/内联样式）；新内容按 Markdown 存储。

## 7. 代码编辑器与高亮

- 新增 `CodeEditor.vue`（CodeMirror 6）：行号、括号匹配、自动缩进、Tab=4 空格、撤销/重做、当前行高亮、横向滚动、占位符；主题全部使用 `--cogs-*` token，跟随浅色/深色；自动接 Field 的 label/hint/error、`aria-labelledby/describedby/invalid`；带 hidden input，Inertia Form 可直接提交。
- 支持 C / C++ / Python / Pascal / plaintext；Pascal 用 `@codemirror/legacy-modes`。依赖：`codemirror` + `@codemirror/{state,view,commands,language,lang-cpp,lang-python,legacy-modes}` + `@lezer/highlight`。
- `CodeBlock.vue` 重构：highlight.js（已有依赖）映射语义 token、语言标签、复制按钮（aria-label、1.8s 状态播报）、CSS counter 行号、横向滚动、行号 sticky。
- 已接入：题目提交（语言切换即时切换高亮）与比赛提交（每个题目 Tab 独立编辑器）；提交详情源码用 CodeBlock 展示。浏览器探针验证：键入 `print(42)` 后隐藏 input 值为 `print(42)`，提交后源码页正常高亮。
- 构建产物中 CodeEditor 独立 chunk（约 493 kB / gzip 167 kB），只在含提交区的页面加载。

## 8. UI 设计系统与页面重构

设计方向：**Modern Editorial Console**。暖纸底、发丝线、单一青绿强调色、13–14px 数据密度、等宽数字、暗色与键盘可达同权。

- Token：三层（primitive → semantic → component），Light/Dark 独立校准，blue/classic 只换强调色。
- 组件：Button/Card/PageHeader/Field/Input/Select/Textarea/Badge/DataTable/EmptyState/Alert/Dialog/Tabs/Dropdown/Pagination/Toast/Icon，共 17 个，无第三方 UI 依赖。
- 布局：桌面侧栏（可折叠）+ 顶栏（面包屑/全局搜索/主题切换/信件/用户菜单）；移动抽屉；跳转链接；Toast；页脚。
- 页面：全部列表页改 DataTable（排序、空态、移动横向滚动），详情页 Card 分栏，表单页单列，认证页窄卡；状态用 Badge，结果用字母芯片。
- 动效：页面过渡（进 160ms/出 120ms，只动 opacity/transform）、按钮 hover/active、Toast/Dialog/Alert/Dropdown 进出、Tabs 指示条、输入 focus；`prefers-reduced-motion` 全部瞬时。
- 可访问性：可见焦点环、Dialog 焦点陷阱/归还、Tabs/Dropdown 键盘、表格 `aria-sort`、图标按钮命名。
- 筛选区：移除筛选 Field 的 hint（改 placeholder），统一 `items-end` + `min-w-0` + 按钮 `self-end`，标签顶对齐、控件底对齐，窄屏自然换行。
- 分页器：中文“上一页/下一页”、`aria-label=第 N 页`、当前页 `aria-current`、页数多时首页/末页/当前±2 + 省略号、单页隐藏；移动端可换行。
- 繁简切换：OpenCC `cn↔tw`，顶栏“简/繁”按钮；偏好写 localStorage `cogs.locale` + cookie `cogs_locale` + `<html lang>`；MutationObserver 在 Inertia 换页后重新应用，代码块/编辑器/输入框不转换；WeakMap 保存原文避免往返漂移。
- 站点文案：新增 `src/site_copy.rs` 与 `cogs:site-copy`，全局设置/帮助/首页/页脚更新为“自豪地采用 Laravel Rust”的新版说明；导入完成后自动刷新文案。

## 9. 验证

- `cargo test`：24 项通过（3 个导入器单测 + api/features/regressions/security/grading/welcome）。
- `npm run types:check`：0 错误。
- `npm run build`：成功。
- 真实数据冒烟：1075 题、41,721 提交、170 场比赛、5,348 条成绩、424 用户；43 条主要路由 200，无 500；92 条路由已注册。
- 实际评测：Python 提交 `aplusb` 得到 `AA`、100 分、AC，并回写用户/题目成绩；提交详情页展示源码、行号、高亮、复制按钮。
- Headless Chrome 检查：1440×1100 与 390 宽无横向溢出、无控制台错误（截图未入库，避免包含用户数据）。

## 10. 已知差距与后续

- 多测试点 zip 答案提交、plugin -1 交互式评测、部分分 P 未实现。
- 历史源码文件不在 2012 备份中，老提交只能显示“源码缺失”；旧页面评论 `aid` 关联可能丢失。
- 比赛列表的状态/关键词筛选目前是前端对本页 30 条生效，服务端筛选待补。
- 后台概览计数、邮件分页、题目导入 FPS 测试数据/分类、测试数据 zip 上传、BBCode 历史文本转换、个人代码打包导出未做。
- 登录/注册无频率限制；导入用户仍使用统一 bcrypt(cogs) 初始口令。
- 后台参数设置仍是原始键值编辑，未按内容类型切换 Markdown 编辑器；旧 BBCode 文本未转 HTML/Markdown。
- 旧站页面内链已做常见路径改写，但仍有少量历史链接可能 404。

## 11. 运行与测试

```powershell
cargo run -- migrate
cargo run -- cogs:import   # 可选，重新导入 2012 备份
cargo run
cargo run -- queue:work
npm run build
cargo test
npm run types:check
```

数据目录：`storage/app/problems/{filename}`、`storage/app/private/source/{sid}.{ext}`、`storage/app/legacy/sql/cogs.sql`。
## 12. 重构前后对比与自我评估

### 12.1 代码规模

| 维度 | 原站（PHP 2012） | COGS-RS（本轮） |
| --- | --- | --- |
| 业务源码文件 | 114 个 `.php`（排除 QuiXplorer / simple_html_dom / JSON.php 等第三方） | 80 个 Rust 文件 + 65 个 Vue/TS 文件 |
| 业务代码行数 | 约 9,048 行 PHP | 约 7,305 行 Rust + 7,767 行 Vue/TS + 1,951 行 CSS |
| 迁移 | 无（直接跑 SQL dump） | 11 个 Rust migration |
| 测试 | 无自动化测试 | 24 项 Rust 测试 + 类型检查 + 构建 |
| 数据库 | MySQL / MyISAM | SQLite（开发）/ 可换 PostgreSQL/MySQL（框架支持） |

行数增加主要来自：类型化模型与迁移、117 个 UI 组件/页面、设计 token、测试与导入器；不是业务复杂度简单翻倍。

### 12.2 实测性能（本机 Windows，开发构建）

| 路由 | 平均延迟（15 次） |
| --- | --- |
| `GET /` | 73 ms |
| `GET /problems` | 40 ms |
| `GET /submissions` | 68 ms |
| `GET /contests` | 26 ms |
| `GET /help` | 19 ms |
| `GET /api/version` | 5 ms |

- 数据库 20.9 MB；Web 进程常驻内存约 41 MB，队列进程约 54 MB。
- 前端构建约 0.7 s；Rust 增量编译约 3 s（依赖已缓存）。
- 导入 9.3 MB SQL dump / 51,602 行：2.14 s。
- 原站 PHP 无法在本机直接跑起来（依赖 2012 年的 PHP/MySQL/Apache 组合），因此以上仅为重构版绝对值，不做虚假的“前后同条件对比”。

### 12.3 这是“超越当年时代限制”，但不是“最新最现代”

**确实超越了 2012 年的限制：**

- Rust 的类型系统、异步队列、结构化错误处理替代了 PHP 过程式脚本与全局变量。
- 自动化测试、迁移、Inertia 单页导航、语义 token 设计系统、暗色模式、键盘可达、reduced-motion，这些在 2012 年的 LAMP + jQuery + Bootstrap 2 时代并不现实。
- Markdown + KaTeX + CodeMirror 6、OpenCC 繁简切换、DOMPurify 净化，内容生产与代码阅读体验是当年的代际提升。
- 权限位、分组递归、赛事保密、评测字母协议等历史语义被显式建模并测试，而不是散落在页面脚本里。

**仍然不是“最新最现代”的实现：**

- 仍是服务端渲染 HTML + Inertia 客户端接管，没有 SSR/流式渲染，也没有边缘缓存或 CDN 部署方案。
- SQLite 开发库、单机队列 worker、无容器化/CI/可观测性栈；生产化需要补 PostgreSQL、Redis、对象存储、指标与告警。
- 前端首屏仍有较大的共享 chunk；CodeEditor 约 493 kB（gzip 167 kB），没有按语言拆分或预加载策略。
- 繁简转换在浏览器 DOM 层完成，不是服务端 i18n；OpenCC 的词语级歧义无法完美处理。
- 没有速率限制、WAF、完整 CSRF/会话轮换策略；评测不是生产级沙箱。
- 测试覆盖核心回归，但远未达到“全路由 + 全权限矩阵 + 浏览器 E2E”的程度。
- 代码里保留了少量历史包袱（如部分页面筛选仍在前端做）。

结论：COGS-RS 是一次**负责任的现代化**——让 2012 年的系统在今天可读、可测、可维护；它不是一篇“2026 最新技术栈最佳实践”的样板，也不假装是。
## 13. 隐私清理与开源

### 13.1 移除的资源

- 删除 `public/images`（108 个历史用户/题目上传图片）、`storage/app/legacy/site`（旧站镜像图片）、`docs/screenshots`（含真实用户名）、模板遗留图片（`resources/images/laravel.svg`、`sky.webp`、`public/favicon.ico`）。
- `.gitignore` 新增 `/public/images/`、`/public/wallpapers/`、`/storage/app/tmp/`；数据库、`storage/app/legacy`、`storage/app/private`、`public/build`、`node_modules`、`target` 均不入库。
- 测试使用内存数据库与临时 `COGS_SOURCE_DIR`，不会读写真实用户源码；清理测试不再删除开发存储。
- 文档中的本机绝对路径已替换为 `<repo>` / `<upstream>` 占位；报告不再嵌入含用户名的截图。

### 13.2 开源

- 仓库：**https://github.com/kingfree/cogs-rs**（public，MIT）。
- README 顶部声明：**未经完整测试与对标**，仅用于开发/教学/内网，不适用于正式比赛。
- `docs/SPEC.md` 是给人类与 Agent 共读的规格：领域模型、权限、路由、评测协议、约束、验收清单。

### 13.3 后续建议

- 补全多测试点 zip 答案、plugin -1、逐点 diff、FPS 导入/导出、BBCode 迁移、邮件分页。
- 生产化：PostgreSQL/Redis、容器与 CI、速率限制、可观测性、评测沙箱隔离。
- 前端：按语言拆分 CodeMirror、优化共享 chunk、补 E2E 与可访问性自动化。