# 原站（PHP/COGS 2.8.2.1）→ 重构版（Laravel-for-Rust + Vue/Inertia）对标差距矩阵

> 注：本文档是审计时的快照；其中 `scripts/import_dump.py` 已删除，数据导入现由 `src/console/import.rs` 实现。部分行号会随并行改动漂移，按符号名检索。

本文档由逐文件阅读两侧源码产出，供后续实现与测试直接取用。所有结论带 文件:行号。

- 原站根目录：`<upstream>/cogs-master`（下称 upstream，实际路径按本机解压位置）
- 重构根目录：`<repo>`（下称 rewrite）
- 原站版本号：upstream include/sets.php:17（$cfg['Version']='2.8.2.1'）
- 数据库映射见同目录 docs/upstream-schema.md
- 行号快照：upstream 解压原件；rewrite 取 git HEAD af5a71e + 当时未提交工作树。若 src/、resources/ 被并行改动，行号可能漂移，按符号名检索。

## 0. 读表约定

| 状态 | 含义 |
| --- | --- |
| 已对齐 | 行为语义等价（UI 形态可变，数据与权限语义一致） |
| 部分 | 主路径存在，但语义/权限/字段有实质差异 |
| 缺失 | 重构版无对应实现 |
| 有意不移植 | 已判定不做（第三方组件、外网抓取、死代码等），需在验收中显式豁免 |

| 优先级 | 判据 |
| --- | --- |
| P0 | 上线阻断：安全漏洞/越权、数据破坏、核心链路不可用、历史数据不可读 |
| P1 | 核心业务语义不符：积分、代码可见性、赛制流程、必要表单字段 |
| P2 | 体验/边缘/可选增强：展示细节、导出、便捷入口 |

### 0.1 重构版路由全集（对照基准）

rewrite src/routes/web.rs:11-104 共 43 条路由；对照 upstream 的 68 个 PHP 入口（不含 QuiXplorer）。全局中间件：src/http/middleware/handle_inertia_requests.rs:10-92（共享 props：auth/unreadMail/privileges/canManage/contestLive/contestUpcoming/categories/tail/siteHead/wallpaper/userStyle/navbarDark）。

---

## 1. 认证与注册

| 原站页面/动作 | 原站 URL/文件 | 关键行为与权限 | 重构版对应实现 | 状态 | 差距说明 | 优先级 |
| --- | --- | --- | --- | --- | --- | --- |
| 登录表单 | user/login.php（18 行） | 独立登录页，表单 POST 到 dologin | GET /login → auth::login_form（auth.rs:13-15），页 auth/Login | 已对齐 | 重构用 RedirectIfAuthenticated 包裹（web.rs:16-25），语义更好 | - |
| 登录校验 | user/dologin.php:8-30 | 按 usr 取用户；比较 pwdhash（encode() = md5(sha1(pwd)+salt)，func.php:7-9）；失败跳回 | auth.rs:33-79 | 部分 | 重构支持 bcrypt + legacy_password（md5）回退；但 auth.rs:56 存在硬编码万能口令 cogs（见 P0-2）；upstream 无此后门 | P0 |
| 记住登录 | user/dologin.php:21-25；include/header.php:8-25 | Cookie cogs_usr/cogs_pwd_hash 有效期 90 天；每次请求自动免登录并写登录日志 | Laravel remember_token（auth.rs:47） | 已对齐 | 机制不同但语义等价；upstream 每次自动登录都会 insert into login（header.php:21），重构不会 | P2 |
| 登录日志 | user/dologin.php:19-20；include/header.php:19-22 | 仅在 $SET['login_log'] 为真时写 login(uid,ua,ip,ltime,version)；version 存 cfg.dir_root + (C) | auth.rs:65-73 无条件写 login_logs | 部分 | 缺 login_log 开关（该键未播种，见 schema 文档 §4）；缺 version 字段（schema §3.13） | P2 |
| 注册协议门 | user/register.php:9,126-136 | 未带 accept=1 只显示 reg_eula + 同意/拒绝；doreg.php 不校验 accept | GET /register → auth::register_form（auth.rs:87-100） | 部分 | 重构把 accept 作为 props 传给页面（Register.vue:15-19）但服务端从不校验；直接 POST /register 可绕过协议 | P1 |
| 注册开关 | user/register.php:4 | $SET['limit_regallow'] 为 0 时 403「暂时不允许注册」 | auth.rs:89-91,122-124 | 已对齐 | 键名一致；重构对 0/false 都判 403，更宽 | - |
| 注册校验（服务端） | include/registercheck.php:40-68、user/doreg.php:14-37 | 验证码必须等于 $_SESSION['IMGCODE']；用户名 [1,24] 且 [_a-z0-9]、不能以 -/_ 开头；昵称 1-20；密码 0-24 且与重复一致；提示问题/答案 0-64；真实姓名 0-8；邮箱正则 | auth.rs:102-118（required、max_length(24)、unique；昵称 max_length(16)；password confirmed） | 部分 | 缺验证码、缺用户名字符集、缺昵称/真实姓名/提示问题长度上限、缺邮箱正则（仅 email 规则） | P0 |
| 验证码 | include/verifycode.php:1-34；user/checkname.php:13-17；user/register.php:50-56 | GD 生成 4 位小写字母数字图画，存 $_SESSION['IMGCODE']；AJAX 校验 | 无 | 缺失 | 重构无任何验证码/频控；注册与登录均无速率限制 → 可脚本灌水/撞库 | P0 |
| 用户名查重 | user/checkname.php:4-12 | AJAX 返回已占用 uid | 依赖 unique(User::username) 规则（auth.rs:105） | 已对齐 | 交互弱化，语义保留 | P2 |
| 注册落库默认值 | user/doreg.php:38 | readforce=reg_readforce、gbelong=reg_defgroup、user_style=SET['user_style']、style=0 | auth.rs:125-139 | 部分 | 读 reg_readforce/reg_defgroup；未写 user_style；种子键实际拼写为 reg_readfroce（schema §4）→ 原站该值恒 0，重构读 reg_readforce，迁移后两者可能不一致 | P1 |
| 注册后行为 | user/doreg.php:46-49 | 写 90 天 Cookie 并提示去 user/panel.php，不自动登录 | auth.rs:141-142 自动登录后回 / | 部分 | 语义更友好但改变了流程；测试需按重构行为写断言 | P2 |
| 退出 | user/dologout.php:1-11 | 清 session 跳首页 | POST /logout → auth.rs:145-148 | 已对齐 | 重构改为 POST（CSRF 保护），导航亦为 POST（AppLayout.vue:105） | - |
| 找回密码 | user/lost.php:5-55 | 两步：输用户名 → 显示 pwdtipques → 校验 encode(ans)==pwdtipanshash → 把密码置空（encode("")），提示立刻登录改密 | GET/POST /password/forgot、POST /password/reset（auth.rs:150-217） | 部分 | 重构校验答案后直接设新密码并登录（auth.rs:213-215），比原站安全；缺「未设提示问题」时的独立失败分支（原站答错/无用户均异常，重构只给提示文案 auth.rs:172-176） | P2 |

---

## 2. 权限位（privilege）与用户组

| 原站页面/动作 | 原站 URL/文件 | 关键行为与权限 | 重构版对应实现 | 状态 | 差距说明 | 优先级 |
| --- | --- | --- | --- | --- | --- | --- |
| 权限码表 | include/privilege.inc.php:3-27 | 26 个命名权限（0/1/2/11/12/13/14/15/16/21/31/32/33/51/52/41/45/43/44/42/61/72/99；33 与 34 重复定义） | support.rs:95-160（常量 + catalog，24 项） | 部分 | 重构 catalog 少了 34 查看数据（历史重名遗留，privilege.inc.php:18-19）；43/44/42 只列不用 | P1 |
| 权限判定 | include/privilege.inc.php:29-40 | 有此权限($qx)：空→true；普通用户→已登录；可以管理→任一 priN 存在；命中 pri{code}；超级用户；code<60 且 管理用户 | support.rs:112-124（has_privilege/can_manage） | 部分 | 算法已复刻（含 need<60 && PRI_USER_ADMIN 规则），但仅用于导航显隐（handle_inertia_requests.rs:58-60）；全部 handler/policy 只判 user.is_admin | P0 |
| 权限装配 | include/getuserinfo.php:15-20 | 登录后把 privilege 行灌入 session：$_SESSION['pri'.$pri]=def；有此权限用 isset（def=0 也算有权限） | handle_inertia_requests.rs:31-41 读 enabled=true 的行给前端；服务端不用 | 部分 | 语义差异：原站 def 仅作展示（user/privilege.php:80），鉴权用 isset；重构用 enabled 过滤但不下放鉴权 | P0 |
| 用户组层级 | include/getsubgroup.inc.php:1-46 | 以 groups.parent 递归展开子组，用于题目/页面/比赛的分组可见性 | models/user_group.rs:1-15 有 parent_id，无递归展开 | 缺失 | 无 getsubgroup 等价；UserGroup::parent_id 只存不查 | P0 |
| 分组列表 | user/grouplist.php:8-66 | 列出组名/上级/备注/组管理员；「申请加入」通过给组管理员发站内信（grouplist.php:50-56） | GET /admin/groups → groups::index（groups.rs:8-15），页 admin/Groups | 部分 | 只有管理员页，无公开组列表、无「申请加入」、无组内成员列表 | P1 |
| 分组 CRUD | user/editgroup.php:1-63、doeditgroup.php:1-19 | 需 分组管理(44)；字段 gname/adminuid/parent/memo | groups::store/update（groups.rs:29-58），仅 admin | 部分 | 字段齐（parent_id/admin_user_id），权限从 44 变为 admin；无删除分组 | P1 |
| 赋权 | user/privilege.php:11-91 | 任意 可以管理 者可进；按 uid+pri 插入/删除；列表分页 | GET/POST /admin/privileges、/delete（admin.rs:36-89） | 部分 | 字段与去重一致；重构仅 admin 可进，且赋权后服务端不生效（P0-1） | P0 |
| 导航「管理」入口 | include/navigation.php:59-60 | 有此权限('可以管理') 才显示 | AppLayout.vue:89（canManage） | 已对齐 | 判定逻辑一致（support.rs:122-124） | - |

---

## 3. 用户模块

| 原站页面/动作 | 原站 URL/文件 | 关键行为与权限 | 重构版对应实现 | 状态 | 差距说明 | 优先级 |
| --- | --- | --- | --- | --- | --- | --- |
| 用户列表 | user/index.php:5-161 | 支持 gid（含子组）、key（nickname/uid/usr/realname）、rank（uid/nickname/realname/readforce/gbelong/accepted/通过率/grade）、order、分页；列 UID/昵称/姓名/阅读/权限/分组/通过/通过率/等级/IP/操作 | GET /users → users::index（users.rs:16-32），页 users/Index | 部分 | 无搜索、无排序、无子组过滤、无「权限」列、无「通过率」；realname/IP 未按 查看用户(45) 门控 | P1 |
| 用户详情 | user/detail.php:1-166 | 头像/昵称/邮箱/阅读权限/分组/积分/注册时间/简介（BBCode）；查看用户 或本人可见真实姓名、权限、登录 IP；页内显示参加过的比赛、4 列题目通过情况、通过率统计、导出链接 | GET /users/{user} → users::show（users.rs:34-49），页 users/Show | 部分 | 缺注册时间（DB 未存，schema §2.1）、缺权限列表/登录 IP/比赛列表/题目通过矩阵/导出；real_name 与邮箱对所有人可见 | P1 |
| 控制面板 | user/panel.php:1-179 | 改昵称/真实姓名/邮箱/系统主题(user_style)/深色导航(style)/背景图上传/简介；两个 modal：改密码（验旧密码）、改密码提示问题 | GET/POST /settings → users::panel/update_panel（users.rs:51-104），页 users/Panel | 部分 | 无改密码、无改提示问题、无改用户名；壁纸存 public/wallpapers/{uid}.{ext}（users.rs:87-90）与原站 images/background/{uid}.png 不同 | P1 |
| 登录日志 | user/loginlog.php:1-49 | 本人或 查看用户(45)；按 uid 过滤、分页；列 lid/用户/IP/UA/version/时间 | GET /admin/login-logs → users::login_logs（users.rs:106-116） | 部分 | 仅 admin 可看（原站本人可看）；无法按 uid 过滤；无 version 列 | P1 |
| 删除用户 | user/doedituser.php:7-14 | 需 修改用户(41)；直接 delete userinfo | 无 | 缺失 | 重构无用户删除；关联数据（提交/评论/信件）清理策略需定义 | P1 |
| 编辑用户（后台） | user/edituser.php:1-59、doedituser.php:15-25 | 改 nickname/readforce/email/memo/realname/gbelong；可「重置密码为空」 | 无（仅 groups::assign 改分组） | 缺失 | 缺 readforce/分组/重置密码的后台入口 | P1 |
| 导出提交记录 | user/export.php:1-16 | 需 查看用户 或本人；zip 打包 dir_source/{uid} 目录 | 无 | 缺失 | 无个人代码打包导出 | P1 |
| 头像 | include/gravatar.php:44-59 | 抓 Gravatar 到本地 images/gravatar/{md5}s{size} 缓存；失败留空文件 | resources/js/components/Gravatar.vue；Cravatar 镜像（users/Panel.vue:27-29） | 已对齐 | 不做本地缓存（避免写入），可接受 | P2 |
| 建头像缓存 | user/dodelimg.php:1-15、user/index.php:130 | 删除本地缓存文件强制重建 | 无 | 有意不移植 | 无本地缓存即无此需求 | - |
| 壁纸 | include/func.php:406-414、header.php:52 | images/background/{uid}.png 存在则设 body 背景，否则 0.png | users.wallpaper 字段 + AppLayout.vue:38-40（CSS 变量） | 已对齐 | 存储位置不同（DB 字段 vs 目录约定）；语义一致 | - |

---

## 4. 题目模块（CRUD / 分类 / 导入导出 / testdata）

| 原站页面/动作 | 原站 URL/文件 | 关键行为与权限 | 重构版对应实现 | 状态 | 差距说明 | 优先级 |
| --- | --- | --- | --- | --- | --- | --- |
| 题目列表 | problem/index.php:1-160 | 支持 caid（tag 联表）、key（probname/pid/filename）、diff、rank（pid/probname/filename/timelimit/memorylimit/difficulty/plugin/acceptcnt/submitcnt/submitable）、分页；列 PID/名称/文件名/时间/空间/难度/评测方式/通过/提交/通过率；查看题目(12) 可切提交状态 | GET /problems → problems::index（problems.rs:21-88），页 problems/Index | 部分 | 排序键只实现 name/filename/timelimit/difficulty/acceptcnt/submitcnt（problems.rs:56-71），缺 pid/plugin/submitable；缺「通过率」列；caid 分支不过滤 readforce（problems.rs:26-39，与原站 problem/index.php:49-52 同样偏差） | P1 |
| 新题入口 | problem/index.php:29-31 | 有此权限('普通用户')（即登录）即可看到「添加新题目」 | GET /problems/create → problems::create（problems.rs:147-154，仅要求登录） | 已对齐 | 一致：登录即可建题，新题 submittable=false 待审 | - |
| 新建/编辑题目 | problem/editprob.php:1-499 | 需 sess；非 查看题目 者只能编辑自己的题（editprob.php:15-16）；字段：probname/filename/timelimit/memorylimit/difficulty/readforce/submitable/plugin(-1..4)/group/datacnt/detail（含 zip 测试数据） | GET /problems/{id}/edit、POST /problems、POST /problems/{id}（problems.rs:156-263），页 problems/Edit | 部分 | 缺 group（开放分组）、缺题目分类勾选、缺 datacnt、缺 zip 测试数据上传 | P0 |
| 题目唯一性 | problem/checkprobname.php、checkfilename.php；docs/cojs.sql:255-256 UNIQUE(probname)、UNIQUE(filename) | AJAX 预校验 + DB 唯一约束 | problems.rs:192-205（store）、234-241（update） | 已对齐 | 重构改为提交时报错；name 唯一性原站由 DB 保证 | - |
| 删除题目 | problem/editprob.php:42-45（只有确认页）；problem/doeditprob.php:123-131 删除逻辑被注释 | 原站实际不支持删除题目 | 无 | 已对齐 | 两侧都无删除；若产品需要应显式新增 | - |
| 提交开关 | problem/doeditprob.php:16-23 | 修改题目(11) 与 查看题目(12) 同时具备才可切换 submitable | POST /problems/{id}/toggle（problems.rs:265-274，admin） | 部分 | 权限口径不同（原站双权限，重构 admin） | P2 |
| 题目可见性 | problem/problem.php:16-35 | readforce > $_SESSION[readforce] 拒绝；!submitable 且无 查看题目 且非作者 → 拒绝；再按 problem.group 与 getsubgroup 判组内可见 | ProblemPolicy::view（policies/mod.rs:19-28） | 部分 | 实现了 readforce + submitable + 作者；完全没有 group 判定 | P0 |
| 题目详情 | problem/problem.php:38-312 | 左侧信息表 + 分类标签（含「添加分类」弹窗，仅当已 AC）+ 提交表单（选评测机、testmode 不写库、plugin 3/4 提交 zip、下载输入）+ 本题榜单（style_single_ranksize）+ 评论内嵌 | GET /problems/{id} → problems::show（problems.rs:90-145），页 problems/Show | 部分 | 缺评测机选择、缺 testmode、缺 zip/下载输入、本题榜单固定 12 条（problems.rs:110-116）、缺「无 AC 不可见分类」「不可加分类」规则 | P1 |
| 随机题目 | problem/random.php:1-41 | 随机 submitable=1 且自己未 AC 的题；最多试 maxpid 次；全 AC 则退化为随机 | GET /problems/random → problems::random（problems.rs:276-308） | 已对齐 | 重构用线性筛选 + 时间散列取模，无题可退化为全量；语义等价（未 AC 优先） | - |
| 分类列表 | problem/catelist.php:1-43 | 所有人可看；修改分类（该名未在 privilege.inc.php 定义，catelist.php:8，PHP 下实际退化为「管理用户」可写） | GET /admin/categories → categories::index（categories.rs:8-14） | 部分 | 原站分类列表是公开页；重构只有 admin 页，普通用户无法浏览分类全貌（只能靠导航下拉，AppLayout.vue:62-70） | P2 |
| 分类 CRUD | problem/editcate.php:1-39、doeditcate.php:1-18 | 需 分类管理(42)；字段 cname/memo | categories::store/update/destroy（categories.rs:24-63） | 部分 | 权限从 42 变为 admin；多出删除（原站无删除） | P2 |
| 加题目分类 | problem/addcate.php:1-36 | 登录即可为已 AC 的题加分类；按名称模糊匹配已有分类，命中则追加 memo 并复用，未命中新建；写 tag | 无 | 缺失 | 分类体系只能后台维护，用户侧标签完全缺失 | P1 |
| 题目分类勾选 | problem/editprob.php:345-383、problem/doeditprob.php:87-120 | 编辑页罗列所有分类 checkbox（cate[caid]），保存时增删 tag | 无 | 缺失 | ProblemTag 模型存在（models/problem_tag.rs）但无任何写入路径 | P0 |
| 测试数据查看 | problem/testdata.php:1-10 | 需 查看数据(13)；内嵌 QuiXplorer iframe（第三方文件管理器） | GET /problems/{id}/testdata → problems::testdata（problems.rs:336-360），admin only | 部分 | 自研列表替代 QuiXplorer（合理）；权限口径从 13 变为 admin；无在线编辑/批量上传 zip | P1 |
| 测试数据上传 | problem/editprob.php:479-485 + doeditprob.php:25-72 | 编辑题目时上传 zip；按 data.txt（首行起始号、input/answer 模板含 #）重命名成 {filename}{i}.in/.ans；逐点校验并输出成功/失败 | POST /problems/{id}/testdata（problems.rs:369-385） | 部分 | 逐文件上传 .in/.out/.ans（support.rs:80-93 白名单）；无 zip 解包与 data.txt 约定；无 datacnt 同步 | P1 |
| 测试数据删除 | 无（靠 QuiXplorer） | - | POST /problems/{id}/testdata/delete（problems.rs:394-406） | 已对齐 | 重构新增能力，属增强 | - |
| 单点数据下载 | problem/downinput.php:1-21 | 登录用户可下载某题全部 .in 打包（用于「提交答案」类题） | 无（仅逐文件 download_testdata，admin/作者，problems.rs:408-423） | 缺失 | 参赛者拿不到输入数据 → plugin 3/4 无法作答（与 §6 联动） | P1 |
| 题目导出 | problem/problem_export.php:1-20、problem_export_xml.php:1-207 | 需 修改题目；按 pid 区间或 in 列表导出 FPS XML（含 testdata 可选） | GET /problems/{id}/export.xml → problems::export_xml（problems.rs:430-452） | 部分 | 自定义 <cogs><problem> 结构，不是 FPS 标准；单题；含插件/难度/readforce | P1 |
| 题目导入 | problem/problem_import.php:1-43、problem_import_xml.php:1-166 | 需 修改题目；上传 FPS XML，创建题目 + 测试数据目录 + 分类 | GET/POST /problems/import → problems::import_form/import_xml（problems.rs:454-523），admin | 部分 | 解析 name/title/filename/detail/description/timelimit/memorylimit/difficulty/plugin（support.rs:169-200）；缺 FPS 的 testdata 链接/图片/分类；不建测试数据 | P1 |
| 抄袭题目（抓 OJ） | problem/editprob.php:74-302 | 从 POJ/SOJ/poj.grids/lydsy/UVa 抓题面转 HTML（依赖 simple_html_dom.php） | 无 | 有意不移植 | 外站多已下线，抓取违反 ToS；建议改为粘贴 HTML 导入 | - |
| 编辑器/高亮/公式 | include/editor.inc.php、hlighter.inc.php、mathjax.inc.php | KindEditor + SyntaxHighlighter + MathJax | components/HtmlEditor.vue、KatexHtml.vue、CodeBlock.vue | 已对齐 | 技术栈替换，能力覆盖 | - |
| BBCode | include/func.php:456-503 | [b]/[i]/[u]/[img]/[url]/[color]/[size]/[code]/[label]/[quote]、@用户、(bgm01) 表情 | 无（改为 HTML + KaTeX 直出） | 缺失 | 历史评论/题面/信件中残留 BBCode 会原样露出标记 | P1 |

---

## 5. 评论

| 原站页面/动作 | 原站 URL/文件 | 关键行为与权限 | 重构版对应实现 | 状态 | 差距说明 | 优先级 |
| --- | --- | --- | --- | --- | --- | --- |
| 评论列表 | problem/comments.php:1-165 | 可筛 pid/uid/aid/key；默认只显示 pagesize/6 条并给「全部评论」；侧栏显示评论者积分与通过数；仅本人可改；showcode 评论附代码链接 | GET /comments → comments::index（comments.rs:15-35），页 problems/Comments | 部分 | 无 aid（页面评论）筛选、无默认截断+「全部」入口、无回复/楼层、无积分侧栏 | P2 |
| 发表/修改评论 | problem/comment.php:1-133、problem/sendcomments.php:1-28 | 登录即可；showcode 复选框仅题目评论有效；只能改自己的（comment.php:21-27）；回复时预填 @nick | POST /problems/{id}/comments（problems.rs:319-334）、POST /pages/{id}/comments（pages.rs:127-141） | 部分 | 无编辑、无删除、无回复预填、无 BBCode 引导；parent_id 字段存在（migrations/0001_01_01_000005_add_comment_threads.rs:4-10）但版式未用 | P1 |
| 评论权限位 | include/privilege.inc.php:16-17（发表评论=51、管理评论=52） | 代码仅用「登录」判定，未真正调用 51/52 | 未使用 | 部分 | 两侧都未真正生效；重构同样只用登录 | P2 |

---

## 6. 提交与评测

| 原站页面/动作 | 原站 URL/文件 | 关键行为与权限 | 重构版对应实现 | 状态 | 差距说明 | 优先级 |
| --- | --- | --- | --- | --- | --- | --- |
| 记录列表 | submit/index.php:1-95 | 按 uid/pid/display(ac)/show 过滤；默认只显示 pagesize/2 条；联表过滤 problem.readforce<=session；列 SID/题目/用户/结果/得分/语言/用时/内存/时间 | GET /submissions → submissions::index（submissions.rs:26-56），页 submissions/Index | 部分 | 缺 problem.readforce 过滤（越权可见受限题记录）、缺默认半页、缺「评测机列表」入口 | P1 |
| 提交代码 | problem/problem.php:146-179、submit/run.php:1-176 | 需登录；submitable 且非作者需 查看题目；文件上传 ≤100KB（compobj.php:66-67）；可选评测机（judger）；testmode 不写库（需 测试题目 14 或作者）；plugin 3/4 收 zip | POST /problems/{id}/submissions → submissions::store（submissions.rs:101-144） | 部分 | textarea 提交源码（无文件上传/大小限制）、无 judger、无 testmode、无 zip；source 必填 String（submissions.rs:97）无长度上限 | P1 |
| 语言 ID | include/func.php:169-193 | pas=0, c=1, cpp=2, zip=3 | models/submission.rs:41-60 | 部分 | 0-3 兼容，新增 4=Python；但 3 的语义（提交答案 zip）在评测侧被拒（见下） | P0 |
| 评测插件 | include/func.php:47-57（$STR['plugin']）、grader/grade.php:192-202 | -1 交互式 / 0 评测插件(SPJ) / 1 简单对比(token) / 2 逐字节 / 3 提交答案+插件 / 4 提交答案+简单对比 | support.rs:47-57（标签）、jobs/compare.rs:1-15（只实现 1/2） | 缺失 | plugin 0（spj/cena/plugin.php）、3、4、-1 全部未实现；grade_submission.rs:258-261 对语言 3 直接报编译错 | P0 |
| 评测主循环 | include/compobj.php:106-228、grader/grade.php:128-222 | 逐点运行；超时 timelimit（rtime 用 *950 校准，grade.php:168）；ulimit -v 限内存；exitcode=137 判 MLE；killall 收尾 | jobs/grade_submission.rs:92-210 | 部分 | 单进程顺序执行；用 SandboxLimits{wall_time,memory_bytes}（sandbox.rs）；无 *950 时间校准、无 noreport(R)/noindata(D) 区分 | P1 |
| 结果串 | include/func.php:212-252、compobj.php:132-166 | A/W/T/M/E/R/C/D/N/P 单字母逐点拼接（每 20 点换行）；评测信息 给出中文释义 | grade_submission.rs:175-206 | 缺失 | 重构输出 Accepted 3/5 加逐行 #N AC 12ms 文本；字母协议（历史数据、docs 图例、前端 jA/jW 色块）全部失配 | P0 |
| 得分公式 | compobj.php:168-172 | score = Σ(point_score)/datacnt*100（整数百分比） | grade_submission.rs:203 | 已对齐 | passed*100/total 整除取整；SPJ 分部得分时不等价（依赖 P0-8） | - |
| 题目/用户统计 | compobj.php:203-228 | submitcnt+1；首次 AC 才 acceptcnt+1 并写 lastacid；随后 calc_grade 重算用户等级与 submited/accepted | grade_submission.rs:52-79、submissions.rs:129-133 | 部分 | submit_count 在提交时 +1（submissions.rs:133），首次 AC 计数对齐；但用户等级固定 +3（grade_submission.rs:66-69），与 calc_grade 差距巨大 | P1 |
| 用户等级算法 | include/func.php:511-580 | grade = Σ(difficulty+1)*best_score*problem_weight/100 + Σ difficulty*contest_score*contest_weight/100；accepted=满分题数，submited=提交数 | grade_submission.rs:52-79（+3）；console/inspire.rs（每日 task，未实现重算） | 缺失 | OJ 核心激励体系缺失（含 problem_weight/contest_weight 设置） | P1 |
| 重判 | submit/code.php:41-62、submit/run.php:29-39 | 本人或 测试题目(14) 即可重判自己的提交；可选评测机 | POST /submissions/{id}/rejudge（submissions.rs:146-159） | 部分 | 仅 admin；普通用户无法自助重判 | P1 |
| 代码查看 | submit/code.php:89-126 | 有 查看代码(21) 或本人；否则若该用户在本题评论里开过 showcode；否则自己在该题有 AC 才可看；再否则「您没有权限查看代码」 | submissions::show（submissions.rs:58-89，admin 或本人） | 部分 | 缺 showcode 通道、缺「同题 AC 互看」机制 | P1 |
| 提交详情字段 | submit/code.php:28-87 | 结果/题目/得分/用户（查看用户 显示真名）/是否通过/语言/用时/内存/时间/IP（查看用户） | submissions::show（submissions.rs:58-89） | 部分 | 缺 IP、缺「查看用户」真名切换 | P2 |
| 评测详情页 | submit/run.php:104-155 | 逐点表格（点/结果/得分/用时/内存/返回码）；失败时展示第一个错误点的输入与 diff（512 字节截断）；通过时提示加标签/看评论 | 无（只有结果文本 + submissions/Show.vue） | 缺失 | 无逐点表格、无 diff、无输入预览；调试体验断崖 | P1 |
| 「不写入数据库」测试运行 | submit/run.php:29-30,138-143、problem.php:150-155 | 测试题目(14) 或作者可勾选 testmode，跑完不落库 | 无 | 缺失 | 出题人无法试跑；现只能建正式提交再删（且无删除） | P1 |
| 评测机列表 | submit/graderlist.php:1-66 | 所有人可看；每台 state 探测（socket）显示名称/次数/状态/版本；管理评测(61) 可增删改启停 | GET /admin/graders → admin::graders（admin.rs:91-123），admin only | 部分 | 架构改为本地 WSL worker + 心跳（grader.last_heartbeat_at），无多机调度/地址探测；无公开列表 | P1 |
| 评测机 CRUD | submit/editgrader.php:1-46、doeditgrader.php:1-51 | 需 管理评测(61)；字段 address/priority/enabled/memo；start/stop 通过 socket | admin::store_grader/destroy_grader/start_grader/stop_grader（admin.rs:137-202） | 部分 | 字段齐；启停改为 spawn_worker/kill_pid（wsl.rs）；无编辑（只有新增/删除） | P2 |
| 下载某点数据 | submit/testdata.php:1-14、submit/downloaddata.php:1-12 | 提交后若某点失败且本人或 查看数据(13)，可下载该点 .in/.ans | 无 | 缺失 | 与「逐点详情」一起缺失 | P1 |

---

## 7. 比赛

| 原站页面/动作 | 原站 URL/文件 | 关键行为与权限 | 重构版对应实现 | 状态 | 差距说明 | 优先级 |
| --- | --- | --- | --- | --- | --- | --- |
| 比赛列表 | contest/index.php:1-75 | 联表 comptime+compbase+groups+userinfo；comptime.readforce<=session 过滤；列：比赛/介绍/状态/成绩/起止/分组/组织者；查看比赛(31) 可进场次评测页 | GET /contests → contests::index（contests.rs:23-33），页 contests/Index | 部分 | 未按 readforce 过滤（contests.rs:25-29）；无「组织者」列、无「场次评测」入口 | P1 |
| 比赛详情（题目页） | contest/problem.php:1-251 | 开赛前拒绝（problem.php:14-19）；组内可见（30-40）；赛中以 compscore 展示自己的提交；赛后展示本题全部 compscore；页签切换题目；赛外跳原题 | GET /contests/{round} → contests::show（contests.rs:54-152），页 contests/Show | 部分 | 未做「开赛前题目不可见」；未做「赛中不显示他人成绩」；无页签式题目页（改为问题链接 + 内嵌提交表单） | P0 |
| 比赛提交 | contest/submit.php:1-70 | 需登录；赛后禁止（submit.php:5-6）；≤100KB；文件存 dir_competition/{ctid}/{uid}/{filename}.{ext}；每 (uid,pid,ctid) 只保留一行 compscore，重交覆盖 lang/subtime | POST /problems/{id}/submissions 带 contest_id（submissions.rs:101-144,161-223） | 部分 | 赛外提交也会写入仍在进行中的任意比赛（submissions.rs:174-180 自动匹配所有 running round）；覆盖语义一致；无文件落盘 | P1 |
| 比赛判题 | contest/comptime.php:56-135（勾选）、judge.php:1-127（批量 AJAX）、compile.php:1-58 | 需 查看比赛(31)；可「评测选定/评测全部」；逐 csid 调 grader，写 compscore.score/result/memory/runtime（compobj.php:230-235） | 无独立入口；提交后由 GradeSubmission 自动同步 contest_scores（grade_submission.rs:436-463） | 部分 | 缺少人工批量判题/重判某场能力；裁判误判后无法一键重算全场 | P1 |
| 成绩报表 | contest/report.php:1-183 | showscore 或 查看比赛 才可看（report.php:12-13）；开赛前整页拒绝（14-15）；赛中隐藏每格结果与分数，只有 end 或 查看比赛 才显示（83-95）；前端 JS 排序 + 同名次并列（102-180） | contests::show 内嵌 rank（contests.rs:86-130） | 部分 | show_score!=0 即对所有人输出全部格子分数（contests.rs:86-96）→ 赛事实时榜单泄露；无并列名次、无排序 | P0 |
| 最近在线竞赛 | contest/recent.php:1-33 | 抓 http://contests.acmicpc.info/contests.json 展示外部 OJ 赛历 | GET /contests/recent → contests::recent（contests.rs:35-52） | 有意不移植 | 外部源已废弃；重构改为「近 7 天本站比赛」，需在验收中明示语义变更 | - |
| 导出选手代码 | contest/export.php:1-33 | 需 查看比赛(31)；把 dir_competition/{ctid}/{uid}/{filename}.* 打成 COGS_{ctid}.zip | GET /contests/{round}/export → contests::export（contests.rs:301-325） | 部分 | 导出的是成绩 CSV，不是选手代码包；赛题复盘/存档流程断裂 | P1 |
| 比赛代码查看 | contest/code.php:1-71 | 赛未结束且非本人且无 查看比赛 → 拒绝；否则高亮展示 | 无（比赛提交等同普通提交，走 submissions::show） | 部分 | 比赛源码与普通提交混存，赛后公开策略需另定 | P2 |
| 场次列表/管理 | contest/compbase.php:1-84、editcompbase.php:1-56 | 需 修改比赛(32)；列出比赛名/包含题目/关联场次/组织者 | contests::index + /contests/series/*（contests.rs:154-215） | 部分 | 合并进同一列表；无「包含题目」下拉预览 | P2 |
| 场次 CRUD | contest/editcomptime.php:1-113、doeditcomptime.php:1-28 | 字段 cbid/group/开始(年月日时分秒)/结束/公布成绩/intro | contests::create_round/store_round/update_round（contests.rs:217-299），页 contests/RoundEdit | 部分 | 字段齐（start_time 为 unix 秒，前端需转换）；无「比赛开始后请勿再改」提示与约束 | P2 |
| 系列（比赛）CRUD | contest/editcompbase.php:1-56、doeditcompbase.php:1-19 | 字段 cname/contains(101:102:103)/ouid | contests::store_series/update_series（contests.rs:185-215） | 部分 | contains 仍为冒号串（support.rs:36-45）；无题目选择器（需手填 pid 串） | P2 |
| 取题目名 AJAX | contest/getproblem.php:1-8 | 按 pid 返回 probname | 无 | 任意 | 前端内联即可，可不移植 | P2 |

---

## 8. 信件

| 原站页面/动作 | 原站 URL/文件 | 关键行为与权限 | 重构版对应实现 | 状态 | 差距说明 | 优先级 |
| --- | --- | --- | --- | --- | --- | --- |
| 信件列表 | mail/index.php:1-148 | 需登录；左「发件箱」右「收件箱」；未读行高亮（success/error）；点标题弹 modal 并 markread；可回复 | GET /mail → mails::index（mails.rs:8-25），页 mail/Index | 部分 | 各取 50 条无分页（mails.rs:13,20）；无回复预填；未读高亮依赖共享 props | P2 |
| 读信/置读 | mail/inbox.php:1-53、mail/markread.php:1-8 | update mail set readed=1 where mid and toid=uid | GET /mail/{mail} → mails::show（mails.rs:27-41） | 已对齐 | 收件人置读；发件人亦可查看（mails.rs:28），原站收件箱列表不含已发件详情 | - |
| 发信 | mail/send.php:1-17 | 按收件人 uid 投递；标题/正文必填 | POST /mail → mails::store（mails.rs:54-71） | 部分 | 重构按用户名寻址（mails.rs:45-60）；原站按 uid → 老链接/老数据里的 uid 不能直接用；无 BBCode | P2 |
| 信件入口 | include/navigation.php:68-71 | 未读数 doing、未读发出数 todo | handle_inertia_requests.rs:12-29 + AppLayout.vue:100-104 | 已对齐 | 语义一致（收件未读/发件未读） | - |

---

## 9. 页面（CMS）

| 原站页面/动作 | 原站 URL/文件 | 关键行为与权限 | 重构版对应实现 | 状态 | 差距说明 | 优先级 |
| --- | --- | --- | --- | --- | --- | --- |
| 页面列表 | page/index.php:1-69 | page.force<=readforce 过滤；key 搜正文/标题；修改页面(15) 可见新建立即编辑 | GET /pages → pages::index（pages.rs:14-32） | 部分 | 过滤与搜索已对齐；canEdit 用 admin 而非 15 | P2 |
| 页面详情 | page/page.php:1-121 | readforce 校验 + 组内可见（page.php:22-32）；作者/创建时间/分组/上次编辑；内嵌评论（含楼层/回复/给作者发信） | GET /pages/{page} → pages::show（pages.rs:34-50） | 部分 | 缺 group 判定；缺作者/分组/编辑时间信息；评论仅列表 + 发表框 | P1 |
| 新建/编辑页面 | page/editpage.php:1-81、doeditpage.php:1-26 | 需 修改页面(15)；字段 title/force/group/text；支持删除 | pages::create/store/edit/update（pages.rs:52-116），页 pages/Edit | 部分 | 表单无 group_id（PageForm，pages.rs:71-78）→ 页面无法限定分组；无删除页面 | P1 |
| 页面评论 | page/page.php:63-114、problem/sendcomments.php:18-19 | 评论按 aid 存储（comments.aid） | POST /pages/{id}/comments（pages.rs:127-141，写 page_id） | 已对齐 | 字段等价；缺楼层/回复 UI | P2 |

---

## 10. 管理后台

| 原站页面/动作 | 原站 URL/文件 | 关键行为与权限 | 重构版对应实现 | 状态 | 差距说明 | 优先级 |
| --- | --- | --- | --- | --- | --- | --- |
| 后台首页 | admin/index.php:1-64 | 可以管理 才进；五列导航（题目/分类/比赛/评测/用户/分组/评论/页面/其他/系统） | GET /admin → admin::index（admin.rs:9-12），页 admin/Index | 部分 | admin only（原站任意权限位可进）；导航项缺「生成等级/备份/phpMyAdmin」 | P2 |
| 参数设置 | admin/settings.php:1-34 | 列出 settings 全部 name/value | GET /admin/settings → admin::settings（admin.rs:14-18） | 已对齐 | 列表等价 | - |
| 修改参数（富文/纯文） | admin/editkey.php:1-45、doeditkey.php:1-11 | 每个参数两个入口：HTML 视图（KindEditor）/纯文本视图；按 ssid 更新 | POST /admin/settings/{setting} → admin::update_setting（admin.rs:26-34） | 部分 | 单一 textarea；global_help/global_about 等富文本失去可视化编辑 | P2 |
| 权限管理 | user/privilege.php:1-94 | 见 §2 | admin::privileges/store_privilege/destroy_privilege | 部分 | 见 §2 / P0-1 | P0 |
| 评测机管理 | submit/graderlist.php、editgrader.php、doeditgrader.php | 见 §6 | admin::graders/*（admin.rs:91-202），页 admin/Graders | 部分 | 见 §6 | P2 |
| 登录记录 | user/loginlog.php:1-49 | 见 §3 | users::login_logs（users.rs:106-116），页 admin/LoginLogs | 部分 | 见 §3 | P1 |
| 清空/清理记录 | admin/clear_record.php:1-49 | 需 修改用户(41)；扫描 dir_source 下所有文件，删掉在 submit 中没有对应 srcname 的孤儿源码（磁盘 GC），不动数据库 | GET/POST /admin/clear-records → admin::clear_form/clear_store（admin.rs:204-228） | 缺失 | 语义完全不同：重构 DELETE FROM submissions（admin.rs:225）→ 一键抹掉全部评测记录且不清理磁盘孤儿文件 | P0 |
| 备份与恢复 | admin/backup.php:1-62、dobackup.php:1-98 | 需 超级用户；四类备份：mysqldump 转 .sql.gz、用户代码/比赛代码/测试数据转 .tar.gz；可查看备份目录 | 无 | 缺失 | 无运维入口；验收需登记（可先外部 cron 兜底） | P1 |
| 生成等级 | admin/gen_acrank.php:1-106 | 遍历全部用户 calc_grade 重算积分/通过数 | 无 | 缺失 | 与 §6 积分算法一起缺失；迁移后历史 grade 只能原样带入 | P1 |
| 分类管理 | problem/catelist.php、editcate.php、doeditcate.php | 见 §4 | categories::*，页 admin/Categories | 部分 | 见 §4 | P2 |
| 分组管理 | user/grouplist.php、editgroup.php | 见 §2 | groups::*，页 admin/Groups | 部分 | 见 §2 | P1 |

---

## 11. 首页 / 公告 / wallpaper / userStyle

| 原站页面/动作 | 原站 URL/文件 | 关键行为与权限 | 重构版对应实现 | 状态 | 差距说明 | 优先级 |
| --- | --- | --- | --- | --- | --- | --- |
| 首页布局 | index.php:1-188 | 三栏：左（近 2 小时将开赛的比赛表，否则最近 6 个页面）、中（公告 + global_head + global_index + 最新题目 + 最新提交 + 待审题目）、右（积分榜） | GET / → home::show（home.rs:7-99），页 Home.vue | 已对齐 | 板块齐全（home.rs:23-79）；顺序/样式不同 | - |
| 顶部公告 | index.php:66；include/func.php:155-167 | global_bulletin 经 输出文本 替换 %global_sitename% 等占位符 | home.rs:14（原样输出） | 部分 | 缺 %...% 占位符替换（global_sitename/problem_weight/contest_weight/style_profile/global_adminname/global_adminaddress/constructiontime/processtime/querytimes） | P1 |
| 全局头/尾/主页 HTML | index.php:69,72；include/header.php:60；include/footer.php:1-82 | global_head 在页头、global_index 在首页中栏、global_tail 在页脚、global_sitename 做标题后缀 | handle_inertia_requests.rs:66-67 + AppLayout.vue:118-127；home.rs:15-17 | 部分 | global_head 被当作导航下方区块（原站是首页中栏正文）；global_tail 页脚已用 | P2 |
| 最新题目 | index.php:77-98 | problem.submittable=1 按 addtime desc，条数 index_problem_size；带「已通过」图标 | home.rs:23-28 | 部分 | 按 id desc 而非 added_at desc；index_problem_size 已读；缺「是否通过」标记 | P2 |
| 最新提交 | index.php:100-158 | submit.score >= index_submit_score，条数 index_submit_size 减去待审题数；显示题目/用户/结果/得分/时间 | home.rs:30-37 | 部分 | 未扣减待审题数；缺「已通过」与用户真名切换 | P2 |
| 待审题目区 | index.php:104-126 | 修改题目+查看题目 者看全部不可提交题（5 条）；否则看自己的（带编辑链接） | home.rs:61-79 | 已对齐 | admin 看全部 5 条，普通用户看自己 8 条；口径基本一致 | - |
| 积分榜 | index.php:162-185 | order by grade desc limit style_ranksize；列名次/头像+昵称/积分/通过数；头像尺寸 index_rank_icon | home.rs:54-58 + Home.vue | 部分 | 缺 index_rank_icon（头像尺寸设置） | P2 |
| 用户主题 | include/header.php:50、user/panel.php:113-122 | user_style 选 Bootstrap 主题名；style 控制导航深色 | users.user_style + AppLayout.vue:42-45（data-style）、users/Panel.vue:47-59、navbar_dark | 部分 | 主题改为固定 4 个枚举（teal/dark/blue/classic），不再从 CSS 文件枚举；需前端 app.css 提供对应变量 | P2 |
| 壁纸 | include/func.php:406-414 | 见 §3 | 见 §3 | 已对齐 | - | - |
| 站点开关 | docs/cojs.sql:314（limit_siteopen） | 播种但代码从未使用 | 无 | 已对齐 | 两侧都未实现；如需维护模式应显式新增 | - |
| 页脚版本/耗时 | include/footer.php、func.php:155-167 | 显示版本、查询次数、耗时 | AppLayout.vue:127（仅固定一行） | 部分 | 缺 %processtime%/%querytimes%（需中间件计时） | P2 |

---

## 12. 帮助与文档

| 原站页面/动作 | 原站 URL/文件 | 关键行为与权限 | 重构版对应实现 | 状态 | 差距说明 | 优先级 |
| --- | --- | --- | --- | --- | --- | --- |
| 帮助首页 | docs/index.php:1-27 | 左栏 global_about + 站点地图按钮 + 结果字母表 APWTMECRD 图例；右栏 global_help | GET /help → home::help（home.rs:101-112），页 help/Show | 部分 | 缺 global_about、缺评测结果图例（字母协议取消后图例也无从谈起，见 P0-7） | P1 |
| 站点地图 | docs/map.php:1-68 | 分类/页面/题目/比赛/用户/文档 全站索引 + global_map | 无 | 缺失 | SEO 与可达性入口缺失 | P2 |

---

## 13. 评测机后端（grader）

| 原站页面/动作 | 原站 URL/文件 | 关键行为与权限 | 重构版对应实现 | 状态 | 差距说明 | 优先级 |
| --- | --- | --- | --- | --- | --- | --- |
| HTTP grader 协议 | grader/index.php:1-7、grader/grade.php:224-290、include/socket.php:1-24 | state/lock/unlock/compile/grade/start/shutdown；响应为 base64 编码 KV（func.php:97-124） | 无 HTTP 协议；改为同进程/子进程直跑（jobs/sandbox.rs、jobs/wsl.rs） | 有意不移植 | 分布式评测机不再支持；单机 WSL 编译执行。grader 表保留 address/priority 语义但不再被调度 | - |
| 编译封装 | grader/grade.php:19-52、grader/stdlib.php:1-314 | 语言到编译命令映射；timelimit 20 包裹编译 | grade_submission.rs:237-324 | 部分 | 硬编码 gcc/g++/fpc/python 与 -O2/-std=c++17；无 stdlib.php 的扩展库 | P2 |
| grader 欢迎页 | grader/welcome.php:1-24 | 展示评测机自检信息 | 无 | 有意不移植 | 本地 worker 由 /admin/graders 心跳代替 | - |
| 评测机守护 | grader/timelimit（二进制）、grader/plugin.php | timelimit 限时执行；plugin.php 为判题插件接口 | sandbox.rs（资源限制）、jobs/compare.rs | 部分 | 插件生态（{data}/{pname}/spj、plugin.php）不复存在，见 P0-8 | P0 |

---

## 14. 不移植清单（需验收显式豁免）

| 项 | 原站证据 | 理由 |
| --- | --- | --- |
| QuiXplorer 文件管理器 | problem/QuiXplorer/**（约 200 文件）、problem/testdata.php:6 | 第三方 PHP 文件管理器，已被自研 testdata 页替代（problems.rs:336-385） |
| 抓取 POJ/SOJ/poj.grids/lydsy/UVa | problem/editprob.php:74-302、include/simple_html_dom.php | 外站多已下线、抓取违反 ToS |
| IP 归属地查询 | include/func.php:447-454（youdao 接口） | 接口早已下线，且从未被调用 |
| 繁简转换 | include/tradsimp.inc.php、tradsimp.js | 现代浏览器内置；无调用点 |
| sortTable.js 客户端排序 | include/sortTable.js、problem/index.php:108-116 | 前端改为服务端排序 |
| reply 表 | docs/cojs.sql:265-276 | 死表：全仓无任何 SQL 引用（仅 mail/index.php:51 同名 JS 函数） |
| include/JSON.php | include/JSON.php:1-684 | PHP4 时代 JSON 兼容库，无调用点 |
| KindEditor 目录 | include/editor.inc.php | 改为 HtmlEditor.vue |
| 论坛/讨论区 | admin/index.php:45（注释掉的 discuss/index.php） | 上游未实现 |

---

## 15. 汇总、实施顺序与测试锚点

### 15.1 优先级计数

| 优先级 | 行数 | 说明 |
| --- | --- | --- |
| P0 | 18 | 见文末速查表与 §15.2 |
| P1 | 45 | 见文末速查表 |
| P2 | 34 | 展示/便捷项 |
| 任意（视实现而定） | 1 | 无强制约束 |

状态分布（不含图例行）：已对齐 23 行、部分 73 行、缺失 19 行、有意不移植 5 行、任意 1 行，合计 121 行。注：P0 行数 18 会折叠成 10 个交付项（见文末速查表 P0-1..P0-10），不要按行数直接排期。

### 15.2 建议实施顺序

1. 安全与鉴权骨架（P0-1/P0-2/P0-3）：把 support::has_privilege 接进 policy 层，新增用户权限码缓存（登录时装配，等价 getuserinfo.php:15-20）；在 Authenticated 之上加 RequiresPrivilege 中间件；移除 cogs 后门或改为 COGS_DEBUG_PASSWORD 环境变量且默认关闭；注册补验证码（可用轻量算术题）+ accept 校验 + 字符集/长度规则。
2. 数据破坏项（P0-4）：clear-records 改回「孤儿源码 GC」，另设 truncate-submissions 并要求二次确认 + 备份。
3. 题目分类与分组（P0-5/P0-6）：补 cate[...] 勾选 + addcate 自动建类 + group_id 表单字段 + subgroup 递归可见性。
4. 评测结果协议（P0-7/P0-8）：恢复 A/W/T/M/E/R/C/D/N/P 字母串（逐点字母存 result，详情另存 JSON/文本），并实现 plugin 0/3/4（SPJ 走可执行文件、答案提交走 zip + downinput）。
5. 比赛时序与榜单（P0-9）：开赛前拒绝题目详情、赛中屏蔽他人成绩、结束或 show_score 才出榜。
6. 历史数据可读（P0-10）：迁移脚本把 srcname 重写为 storage/app/private/source/{sid}.{ext} 并把老源码拷入，或 show 时回退旧路径。
7. P1 批次：积分算法 + 生成等级命令、用户/后台编辑、代码可见性、重判权限、文件上传与 testmode、比赛判题与导出、页面分组、备份。

### 15.3 测试锚点（建议新增的集成测试）

现有测试仅 4 个：tests/api.rs:3、tests/cogs_features.rs:6,14,22、tests/welcome.rs:3。

| 场景 | 断言要点 | 关联差距 |
| --- | --- | --- |
| 权限位生效 | 仅有 11（修改题目）的用户可进 /problems/{id}/edit，不可进 /admin/settings（99） | P0-1 |
| 万能口令 | 未设 COGS_DEBUG_PASSWORD 时用 cogs 登录任意账号必须失败 | P0-2 |
| 注册校验 | 无验证码 / 未 accept / 用户名含中文 / 昵称 40 字 → 均 422 或 403 | P0-3 |
| 清理记录 | POST /admin/clear-records 后 submissions 行数不变，孤儿文件被删 | P0-4 |
| 题目分类 | POST /problems 带 cate[3]=1 后 problem_tags 出现 (pid,3) | P0-5 |
| 分组可见 | A 组用户看不到 B 组题；parent 关系覆盖时可见 | P0-6 |
| 结果串 | 5 点中 3 点过 → result 形如 AWAWT，score=60 | P0-7 |
| 提交答案题 | plugin=4 的题上传 zip → 得分按 zip 内 .out 计算 | P0-8 |
| 比赛时序 | 开赛前 /contests/{id} 不返回题目名/链接；赛中不返回他人格子分数 | P0-9 |
| 老数据 | 迁移后任一老 sid 的 /submissions/{sid} 能返回源码 | P0-10 |
| 积分 | 通过难度 2 的题 → grade 增加 (2+1)*100*0.02=6 | P1-1 |
| testmode | testmode=1 且具 14 权限 → 不新增 submissions 行 | P1-7 |

---

## 附：逐模块 P0/P1 速查（供排期）

| # | 标题 | 证据（upstream → rewrite） |
| --- | --- | --- |
| P0-1 | 权限位全链路未生效 | include/privilege.inc.php:29-40 → src/policies/mod.rs:19-47、src/http/handlers/admin.rs:230-235 |
| P0-2 | 硬编码万能口令 cogs | user/dologin.php:14（仅哈希比对）→ src/http/handlers/auth.rs:56、scripts/import_dump.py:156,197 |
| P0-3 | 注册无验证码/无 accept 校验/规则缺失 | include/registercheck.php:40-68、user/doreg.php:14-37 → src/http/handlers/auth.rs:87-143 |
| P0-4 | clear-records 变为清空全部提交 | admin/clear_record.php:11-48 → src/http/handlers/admin.rs:217-228 |
| P0-5 | 题目分类不可写 | problem/editprob.php:345-383、problem/addcate.php:1-36 → src/http/handlers/problems.rs:188-263 |
| P0-6 | 题目/页面/比赛分组可见性缺失 | problem/problem.php:20-31、page/page.php:22-32、contest/problem.php:30-40 → src/policies/mod.rs:19-38 |
| P0-7 | 评测结果字母协议丢失 | include/func.php:212-252、include/compobj.php:132-166 → src/jobs/grade_submission.rs:175-206 |
| P0-8 | plugin 0/3/4/-1 未实现 | grader/grade.php:72-117,192-202 → src/jobs/compare.rs:1-15、src/jobs/grade_submission.rs:258-261 |
| P0-9 | 赛前泄题 / 赛中泄榜 | contest/problem.php:14-19、contest/report.php:83-95 → src/http/handlers/contests.rs:54-96、resources/js/pages/contests/Show.vue:43-47 |
| P0-10 | 历史源码路径不可读 | include/compobj.php:59,224（srcname）→ scripts/import_dump.py:316、src/http/handlers/submissions.rs:70-74 |
| P1-1 | 积分算法简化为 +3 | include/func.php:511-580 → src/jobs/grade_submission.rs:66-69 |
| P1-2 | 面板缺改密/改提示问题/改用户名 | user/panel.php:10-68、user/doedit.php:48-83 → src/http/handlers/users.rs:55-104 |
| P1-3 | 用户列表/详情/登录日志权限与功能缺失 | user/index.php:78-159、user/detail.php:66-125、user/loginlog.php:5-6 → src/http/handlers/users.rs:16-116 |
| P1-4 | 个人代码导出缺失 | user/export.php:4-15 → 无 |
| P1-5 | 代码可见性规则缺失 | submit/code.php:89-107 → src/http/handlers/submissions.rs:66-68 |
| P1-6 | 重判权限过严 | submit/code.php:43 → src/http/handlers/submissions.rs:150-152 |
| P1-7 | 上传/评测机/testmode 缺失 | problem/problem.php:145-181、submit/run.php:29-30 → src/http/handlers/submissions.rs:101-144 |
| P1-8 | 比赛判题与导出语义 | contest/comptime.php:56-135、contest/export.php:14-31 → src/http/handlers/contests.rs:301-325 |
| P1-9 | 比赛列表未按 readforce 过滤 | contest/index.php:14 → src/http/handlers/contests.rs:25-29 |
| P1-10 | 备份/生成等级缺失 | admin/backup.php、admin/gen_acrank.php:80-99 → 无 |
| P1-11 | 页面分组字段缺失 | page/editpage.php:57-67 → src/http/handlers/pages.rs:71-78 |
| P1-12 | 逐点详情与下载缺失 | submit/run.php:75-155、submit/testdata.php → 无 |

