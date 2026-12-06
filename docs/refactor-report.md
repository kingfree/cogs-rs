# COGS 重构报告

> 对象：COGS-RS 仓库（Laravel for Rust + Vue 3/Inertia 重构版）；对标 kingfree/cogs（PHP 2.8.2.1，CmYkRgB123 Online Grading System）。
> 日期：2026-12-02。本报告是**那一轮**的历史记录，不代表当前状态；后续改动（npm→bun、测试扩充、性能基准、发布流程）见 git 历史与 README。

## 1. 结论

1. **行为对标与补齐**：逐文件对照原站 68 个 PHP 入口，形成 330 行差距矩阵（已对齐 23 / 部分 73 / 缺失 19 / 有意不移植 5），并落地权限位、分组可见性、赛事保密、注册校验、清理语义、评测字母协议、积分公式等关键差距。
2. **UI 现代化**：建立 Modern Editorial Console 设计系统（三层 token、17 个无依赖组件、浅色/深色/blue/classic 主题、可访问性与 reduced-motion），重构全部业务页面与全局布局。
3. **工程收敛**：数据导入由 Python 改为 Rust；富文本统一 Markdown；代码提交/展示接入 CodeMirror 6 与 highlight.js；测试从 5 个扩展到 24 个并通过。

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
- 矩阵：`docs/upstream-parity.md`（逐模块、逐行为，带 文件:行号 证据与优先级）；数据库映射：`docs/upstream-schema.md`（17 表逐字段、索引差异、迁移丢失项、settings 33 键、权限码表）。

## 4. 后端行为补齐

### 4.1 权限与可见性

- 新增 `support::privilege_codes/can`（超级用户全放行；管理用户对 `<60` 放行；其余按权限码）；后台、题目编辑/数据、页面编辑、比赛管理、分组/分类、用户编辑、登录日志、权限管理全部改为权限码判定，不再只认 `is_admin`。
- 新增 `support::subgroup_ids/group_allows`，复刻 `getsubgroup` 递归，用于题目/页面/比赛的开放分组。
- 未登录只能看到 `read_force <= 0` 的题目；开赛前只显示场次外壳、不下发题目与榜单；赛中只返回本人成绩，赛后或 `查看比赛` 才出完整榜单。
- 历史孤儿行（提交/评论/信件/权限/赛事成绩）通过可选关系容忍，不再 500。

### 4.2 认证与用户

- 注册增加服务端算术验证码（答案存 session）、协议 `accept` 强制校验、用户名/昵称/真实姓名/提示问题长度与字符集；移除“任意用户输入 cogs 即可登录”的绕过，仅保留导入用户的 bcrypt(cogs) 与旧 MD5 升级。
- 新增 `/settings/password`、`/settings/security`（校验当前密码）；登录日志支持本人查看与 `?uid=` 过滤。
- 用户列表支持 `gid`（含子组）/`key`/`rank`/`order`；详情新增已解决题目、最近比赛成绩、`canViewUser`（真实姓名/IP 门控）、`registered_at`。
- 新增后台用户编辑/删除（`/admin/users/{user}/edit`），支持改昵称/邮箱/真实姓名/简介/阅读权限/分组、重置密码。

### 4.3 题目与分类

- 表单补 `group_id`、`data_count`、分类多选，保存时同步 `problem_tags`；已 AC 选手可加分类（`POST /problems/{id}/tags`，对应原站 `addcate`）。
- 列表补 `pid`/`plugin` 排序、匿名可见性对齐原站；测试数据权限从 admin 改为 `查看数据` 或作者；源码读取失败回退 `storage/app/private/source/{sid}.{ext}` 并提示“源码未迁移/缺失”。

### 4.4 比赛

- 比赛提交必须携带 `contest_id`：校验场次存在、进行中、题目属于该系列、阅读权限与分组，不再把任意进行中比赛自动写入成绩。
- 榜单赛中只返回本人记录，赛后/特权可见完整榜单；导出要求已结束或 `查看比赛`；管理改权限位 32；列表按 `read_force` 过滤。

### 4.5 评测

- 逐点结果改回原站字母协议 `A/W/T/M/E/R/C/D/N/P`（每 20 点换行），第二行起保留人类可读详情；历史纯字母与旧文本均可解析（`src/models/submission.rs`）。
- 插件：0 用题目目录 checker（input/output/answer，退出码 0=AC，缺失回退简单对比）；1/4 分词；2 逐字节；3 checker + 提交答案（语言 3 单点纯文本，多点提示需 zip）。
- 等级改回原站公式 `Σ(难度+1)×最高分×0.02 + Σ(难度+1)×比赛得分×0.01`，AC 后重算；新增 `POST /admin/rank/recalculate`。
- 代码可见性：本人 / `查看代码` / 评论 `show_code` / 同题 AC 互看；重判本人或 `测试题目`；IP 与真实姓名按 `查看用户` 控制。

### 4.6 数据与运维

- 新增 `registered_at` 与索引/唯一约束（contest_scores、problem_tags、privileges、submissions、comments、mails、contest_rounds）；新增 `GET /admin/backup`（99）；清空记录改为孤儿源码 GC 并显示待清理列表。

## 5. 数据迁移改为 Rust

`scripts/import_dump.py`（Python + bcrypt + SQLite）重写为 `src/console/import.rs` 纯 Rust：

- 解析 phpMyAdmin MySQL dump：单/双引号、反斜杠转义、双写引号、NULL、多行 `VALUES`。
- 14 张业务表映射、保原 id 与业务时间戳；`uid == 1` 管理员；重复邮箱 `{uid}-{n}-` 后缀；`password = bcrypt("cogs")`，`legacy_password` 保留原 MD5；`registered_at = regtime`。
- 事务内先清业务表，按 500 行一批插入；9.3 MB dump / 51,602 行实测 **2.14s**。
- 行数：users 424、problems 1075、submissions 41,721、problem_tags 1,582、comments 706、contest_scores 5,348、contest_rounds 170、contest_series 155、pages 25、mails 249、categories 76、user_groups 20、privileges 19、settings 32。
- 删除 `scripts/*.py` 共 17 个与 `__pycache__`；解析器带 3 个 Rust 单测。
- 未迁移（原备份本身没有）：login 历史、grader 配置、reply 死表、旧源码/测试数据/壁纸/比赛代码、`comments.aid`。

## 6. 富文本统一为 Markdown

- 新增 `lib/markdown.ts`：`renderMarkdown`（markdown-it `html:false/linkify/breaks`）+ DOMPurify；`renderLegacyHtml` 净化并改写旧站路径（`/cogs/images` → `/images`、`problem.php?pid=N` → `/problems/N`）；`looksLikeHtml` 识别历史 HTML 且不误判代码段。
- 新增 `MarkdownView.vue`（KaTeX auto-render）与 `MarkdownEditor.vue`（工具栏、Ctrl/Cmd+B/I/K、Tab 缩进、编辑/分栏/预览、隐藏 input、字符数）。
- 题目 detail、页面 body、场次 intro 改用 Editor；公告、帮助、题面、评论、页面正文、信件、比赛说明、注册协议改用 View。
- 删除 `HtmlEditor.vue`、`KatexHtml.vue` 与 `@tiptap/*`（连传递依赖 49 个包），构建产物已确认无残留；历史 HTML 只净化不改写，新内容存 Markdown。

## 7. 代码编辑器与高亮

- 新增 `CodeEditor.vue`（CodeMirror 6）：行号、括号匹配、自动缩进、Tab=4 空格、撤销/重做、当前行高亮、横向滚动；只用 `--cogs-*` token 跟随浅色/深色；自动接 Field 的 label/hint/error 与 `aria-labelledby/describedby/invalid`；hidden input 供 Inertia 提交。
- 支持 C / C++ / Python / Pascal（`@codemirror/legacy-modes`）/ plaintext；`CodeBlock.vue` 用 highlight.js 映射语义 token、语言标签、复制按钮（aria-label、1.8s 播报）、CSS counter 行号。
- 已接入题目提交（切语言即切高亮）、比赛提交（每题独立编辑器）、提交详情源码；浏览器探针验证隐藏 input 与高亮正常。CodeEditor 独立 chunk 约 493 kB / gzip 167 kB，只在含提交区的页面加载。

## 8. UI 设计系统与页面重构

Modern Editorial Console：暖纸底、发丝线、单一青绿强调色、13–14px 数据密度、等宽数字、暗色与键盘可达同权。

- Token 三层（primitive → semantic → component），Light/Dark 独立校准，blue/classic 只换强调色。
- 17 个无第三方依赖组件：Button/Card/PageHeader/Field/Input/Select/Textarea/Badge/DataTable/EmptyState/Alert/Dialog/Tabs/Dropdown/Pagination/Toast/Icon。
- 布局：桌面可折叠侧栏 + 顶栏（面包屑/全局搜索/主题切换/信件/用户菜单）、移动抽屉、跳转链接、Toast、页脚。
- 页面：列表页改 DataTable（排序/空态/移动横向滚动），详情页 Card 分栏，表单页单列，认证页窄卡；状态用 Badge，结果用字母芯片。
- 动效：页面过渡（进 160ms / 出 120ms，只动 opacity/transform）、按钮 hover/active、Toast/Dialog/Alert/Dropdown 进出、Tabs 指示条；`prefers-reduced-motion` 全部瞬时。
- 可访问性：可见焦点环、Dialog 焦点陷阱/归还、Tabs/Dropdown 键盘、表格 `aria-sort`、图标按钮命名。
- 筛选区：移除 hint（改 placeholder），统一 `items-end` + `min-w-0` + 按钮 `self-end`；分页器中文“上一页/下一页”、`aria-label=第 N 页`、`aria-current`、首页/末页/当前±2 + 省略号、单页隐藏。
- 繁简切换（OpenCC `cn↔tw`）：偏好写 `localStorage["cogs.locale"]` + cookie `cogs_locale` + `<html lang>`；MutationObserver 换页后重新应用，代码块/编辑器/输入框不转换，WeakMap 保存原文避免往返漂移。
- 站点文案：新增 `src/site_copy.rs` 与 `cogs:site-copy`，导入完成后自动刷新文案。

## 9. 验证

- `cargo test`：39 项通过（3 个导入器单测 + api/features/regressions/security/grading/welcome + `tests/cogs_units.rs` 纯函数 + `tests/cogs_http.rs` HTTP 行为）。
- `bun run types:check` 0 错误；`bun run build` 成功；性能基准 `cargo bench --bench perf`（`benches/perf.rs`）。
- 发布由 `.github/workflows/release.yml` 在 `v*` 标签触发（亦可手动），构建 Linux 发行包并创建 GitHub Release。
- 真实数据冒烟：1075 题、41,721 提交、170 场比赛、5,348 条成绩、424 用户；43 条主要路由 200 无 500；92 条路由已注册。
- 实际评测：Python 提交 `aplusb` 得 `AA`、100 分、AC，并回写用户/题目成绩；提交详情页展示源码、行号、高亮、复制按钮。
- 实测（本机 Windows 开发构建）：`GET /` 73ms、`/problems` 40ms、`/submissions` 68ms、`/contests` 26ms、`/help` 19ms、`/api/version` 5ms；DB 20.9 MB，Web 进程约 41 MB、队列约 54 MB；前端构建约 0.7s、Rust 增量编译约 3s。原站 PHP 无法在本机跑起，故只有重构版绝对值。
- Headless Chrome：1440×1100 与 390 宽无横向溢出、无控制台错误（截图未入库）。

## 10. 已知差距与后续

- 多测试点 zip 答案提交、plugin -1 交互式评测、部分分 P 未实现。
- 历史源码文件不在 2012 备份中，老提交只能显示“源码缺失”；旧页面评论 `aid` 关联可能丢失。
- 比赛列表的状态/关键词筛选目前只对本页 30 条在前端生效，服务端筛选待补。
- 后台概览计数、邮件分页、题目导入 FPS 测试数据/分类、测试数据 zip 上传、BBCode 历史文本转换、个人代码打包导出未做。
- 登录/注册无频率限制；导入用户仍使用统一 bcrypt(cogs) 初始口令。
- 后台参数设置仍是原始键值编辑；旧 BBCode 文本未转 HTML/Markdown。
- 旧站页面内链已做常见路径改写，仍有少量历史链接可能 404。

## 11. 运行与测试

```powershell
cargo run -- migrate
cargo run -- cogs:import   # 可选，重新导入 2012 备份
cargo run
cargo run -- queue:work
bun run build
cargo test
bun run types:check
cargo bench --bench perf
```

数据目录：`storage/app/problems/{filename}`、`storage/app/private/source/{sid}.{ext}`、`storage/app/legacy/sql/cogs.sql`。

## 12. 规模、隐私与开源

- 规模：原站约 9,048 行 PHP（114 个文件）；重构版约 7,305 行 Rust（80 文件）+ 7,767 行 Vue/TS（65 文件）+ 1,951 行 CSS。行数增加来自类型化模型与迁移、117 个 UI 组件/页面、设计 token、测试与导入器。
- 隐私：删除 `public/images`（108 个历史上传图片）、`storage/app/legacy/site`、`docs/screenshots`（含真实用户名）与模板遗留图片；`.gitignore` 新增 `/public/images/`、`/public/wallpapers/`、`/storage/app/tmp/`；测试只用内存数据库与临时 `COGS_SOURCE_DIR`；文档中本机绝对路径替换为 `<repo>` / `<upstream>`。
- 开源：https://github.com/kingfree/cogs-rs（public，MIT）；README 顶部声明未经完整测试与对标，仅用于开发/教学/内网；`docs/SPEC.md` 是人类与 Agent 共读的规格。
- 后续建议：补 zip 多点答案、plugin -1、逐点 diff、FPS 导入/导出、BBCode 迁移、邮件分页；生产化补 PostgreSQL/Redis、容器与 CI、速率限制、可观测性、评测沙箱隔离；前端按语言拆分 CodeMirror、优化共享 chunk、补 E2E 与可访问性自动化。
