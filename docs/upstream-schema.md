# 原站数据库（docs/cojs.sql）与重构版 migrations 映射

> 注：本文档写于“迁移脚本改为 Rust”之前；文中 `scripts/import_dump.py` 已删除，现由 `src/console/import.rs`（`cogs:import`）实现，行号仅作历史对照。

证据基线：upstream docs/cojs.sql（341 行，17 张表，MySQL 5.x / MyISAM，utf8）；rewrite database/migrations/*.rs（7 个迁移文件）+ scripts/import_dump.py（数据迁移脚本，403 行）。迁移执行链按文件名顺序 0001_01_01_000000 → 000007。行号快照：本文件写于 git HEAD af5a71e + 当时未提交工作树，并行改动后按符号名检索。

---

## 0. 命名与类型约定（两侧差异总纲）

| 维度 | 原站 | 重构版 | 处理方式 |
| --- | --- | --- | --- |
| 表名 | 单数（problem/submit/userinfo/mail/page） | 复数（problems/submissions/users/mails/pages） | import_dump.py:160-175 逐表映射 |
| 主键 | 业务自增（pid/sid/uid/caid/gid/ctid/cbid/grid/aid/cid/mid/tid/prid/ssid/lid/rid/csid） | 统一 id | import_dump.py 显式写入原 id 保号 |
| 时间 | 绝大多数为 unix 秒 int(11)；login.ltime 为 datetime | unix 秒 i32（*_at / *_time），另加 created_at/updated_at Timestamp | 见 §6；datetime 需转换 |
| 布尔 | tinyint(4) 0/1（submitable/readed/enabled/def/accepted） | bool | 0/1 → false/true |
| 富文本 | text（HTML 直出） | long_text | 一致 |
| 引擎/事务 | MyISAM，无外键 | 仅建索引，无外键（migrations 只调 table.integer(...).index()） | 等价（都无级联） |
| 字符集 | utf8（mail 为 utf8_bin，区分大小写） | 无（SQLite TEXT） | 排序规则在查询层注意 |

---

## 1. 表级映射总表

| 原站表 | 原站行定义 | 重构表 | 迁移文件 | 状态 |
| --- | --- | --- | --- | --- |
| category | cojs.sql:29-35 | categories | 0001_01_01_000003:4-11 | 已映射 |
| comments | cojs.sql:43-53 | comments | 0003:56-66 + 0005_add_comment_threads:3-17 | 已映射（新增 parent_id/page_id） |
| compbase | cojs.sql:61-69 | contest_series | 0003:86-94 | 已映射 |
| compscore | cojs.sql:77-92 | contest_scores | 0003:110-124 | 已映射 |
| comptime | cojs.sql:100-111 | contest_rounds | 0003:96-108 | 已映射 |
| grader | cojs.sql:119-126 | graders | 0004:4-15 + 0005_add_grader_heartbeat:4-14 | 已映射（新增 pid/last_heartbeat_at/last_error） |
| groups | cojs.sql:141-149 | user_groups | 0003:13-22 | 已映射 |
| login | cojs.sql:164-172 | login_logs | 0004:17-28 | 已映射（缺 version） |
| mail | cojs.sql:180-189 | mails | 0003:140-151 + 0007 兜底 | 已映射 |
| page | cojs.sql:197-207 | pages | 0003:126-138 | 已映射 |
| privilege | cojs.sql:215-221 | privileges | 0003:162-169 | 已映射（def 变 enabled） |
| problem | cojs.sql:236-257 | problems | 0003:24-45 | 已映射 |
| reply | cojs.sql:265-275 | 无 | - | 未映射（死表，见 §2.13） |
| settings | cojs.sql:283-289 | settings | 0003:153-160 | 已映射 |
| submit | cojs.sql:335-351 | submissions | 0003:68-84 | 已映射 |
| tag | cojs.sql:359-366 | problem_tags | 0003:47-54 | 已映射 |
| userinfo | cojs.sql:374-396 | users | 0001_01_01_000000:4-27 + 0006_add_user_style | 已映射（缺 regtime） |
| （无） | - | sessions | 0001_01_01_000000:29-38 | 新增（框架会话） |
| （无） | - | users.email_verified_at / legacy_password / remember_token | 0000:12-15 | 新增 |
| （无） | - | cache / jobs | 0001_01_01_000001 / 000002 | 新增（框架表，空实现） |

统计：原站 17 张 → 映射 16 张（reply 丢弃）→ 重构侧 cogs 表 14 张 + 框架表（users/sessions/cache/jobs）4 张。

---

## 2. 逐表字段映射

### 2.1 userinfo → users

| 原站字段（cojs.sql:374-396） | 类型/约束 | 重构字段（0000:5-27） | 状态 | 备注 |
| --- | --- | --- | --- | --- |
| uid | int unsigned PK AI | id | 已映射 | 保号 |
| usr | varchar(24) UNIQUE | username | 已映射 | 唯一索引保留（0000:7） |
| pwdhash | char(32) 默认 3b46d8d3...（md5 空口令） | password（bcrypt）+ legacy_password | 语义迁移 | import_dump.py:230-231：password=bcrypt(cogs)，legacy_password=原 md5；auth.rs:52-59 兼容旧 md5 |
| pwdtipques | varchar(64) | password_tip | 已映射 | |
| pwdtipanshash | char(32) | password_tip_answer | 已映射 | 原站存 md5(sha1(ans)+salt)（func.php:7-9）；重构 answers_match 只支持明文或 md5（support.rs:202-207）→ 老用户找回密码会失败 |
| nickname | varchar(16) | name | 已映射 | 表单上限 16（users.rs:58），一致 |
| readforce | smallint 0 | read_force | 已映射 | |
| accepted | int 0 | accepted | 已映射 | |
| memo | text | memo | 已映射 | |
| regtime | int 0 | 无 | 缺失 | import_dump.py:241 用导入时刻填 created_at → 注册时间丢失 |
| realname | varchar(16) | real_name | 已映射 | |
| style | int(4) 1 | navbar_dark（bool） | 语义压缩 | 原站 0/1 控制 navbar-inverse（header.php:14） |
| gbelong | int unsigned 1 | group_id | 已映射 | |
| submited | int 0 | submitted | 已映射 | 拼写修正 |
| grade | int NOT NULL（无默认） | grade | 已映射 | 原站插入必须显式给值 |
| email | varchar(256)，不唯一 | email UNIQUE | 已映射 | import_dump.py:136-147 unique_email() 给重复邮箱造后缀 |
| lastip | varchar(16) | last_ip | 已映射 | 原站 16 字节（IPv6 会截断） |
| admin | int(4) 0 | is_admin（bool） | 语义压缩 | import_dump.py:232 额外把 uid==1 强制为管理员 |
| user_style | varchar(20) | user_style | 已映射 | 新增 wallpaper（0006:11-17） |

### 2.2 problem → problems

| 原站字段（cojs.sql:236-257） | 重构字段（0003:24-45） | 状态 | 备注 |
| --- | --- | --- | --- |
| pid | id | 已映射 | |
| probname varchar(50) UNIQUE | name UNIQUE（无长度限制） | 已映射 | 50 字符上限丢失；表单限 120（problems.rs:171） |
| filename varchar(24) UNIQUE | filename UNIQUE | 已映射 | 24 上限丢失；表单限 64 |
| detail text | detail long_text | 已映射 | |
| readforce | read_force | 已映射 | |
| submitable tinyint 1 | submittable bool 默认 true | 已映射 | |
| lastacid | last_ac_user_id | 已映射 | |
| addtime | added_at | 已映射 | |
| addid | author_id | 已映射 | |
| datacnt | data_count | 已映射 | 无表单入口（parity §4） |
| submitcnt / acceptcnt | submit_count / accept_count | 已映射 | |
| timelimit 1000 | time_limit 1000 | 已映射 | |
| difficulty | difficulty | 已映射 | |
| memorylimit int NULL | memory_limit int NULL | 已映射 | |
| plugin 1 | plugin 1 | 已映射 | 取值 -1..4 |
| group 1 | group_id 1 | 已映射 | 无表单入口 |

### 2.3 tag → problem_tags

| 原站 | 重构 | 状态 | 备注 |
| --- | --- | --- | --- |
| tid | id | 已映射 | |
| pid | problem_id（index） | 已映射 | |
| caid | category_id（index） | 已映射 | |
| 无唯一约束 | 无唯一约束 | 一致 | 原站靠 doeditprob.php:109-119 去重；建议补 UNIQUE(problem_id,category_id) |

### 2.4 category → categories

| 原站（cojs.sql:29-35） | 重构（0003:4-11） | 状态 | 备注 |
| --- | --- | --- | --- |
| caid | id | 已映射 | |
| cname varchar(24) UNIQUE | name UNIQUE（无长度限制） | 已映射 | 24 上限丢失；表单限 64 |
| memo | memo | 已映射 | |

### 2.5 comments → comments

| 原站（cojs.sql:43-53） | 重构（0003:56-66 等） | 状态 | 备注 |
| --- | --- | --- | --- |
| cid | id | 已映射 | |
| pid | problem_id（index） | 已映射 | |
| uid | user_id（index） | 已映射 | |
| detail | detail long_text | 已映射 | |
| stime | posted_at | 已映射 | |
| showcode | show_code bool | 已映射 | |
| 无 aid | page_id（0005_add_comment_threads:11-17） | 新增 | 原站建表语句没有 aid 列（cojs.sql:43-49），但 page/page.php:64-66 读 comments.aid → 原站 schema 与代码不一致；线上库很可能手工加过该列，迁移脚本没读 → 页面评论会失去关联 |
| 无 | parent_id（0005:4-10） | 新增 | 无索引；版式未使用 |

### 2.6 测试数据与其他文件（无表，文件系统）

| 原站 | 重构 | 状态 | 备注 |
| --- | --- | --- | --- |
| cfg.testdata/{filename}/{filename}{i}.in/.ans（grader/grade.php:119-126） | storage/app/problems/{filename}/*.in/.out/.ans（grade_submission.rs:402-434） | 语义等价 | 命名从 {filename}{i}.in 改为任意 stem 配对（X.in 配 X.out 或 X.ans）；迁移需重命名 |
| cfg.dir_source/{uid}/{filename}.{ext}.{ts}（compobj.php:59,66-68） | storage/app/private/source/{sid}.{ext}（submissions.rs:119-127） | 语义迁移 | 见 §6.3（历史 srcname 未转换 → P0-10） |
| cfg.dir_competition/{ctid}/{uid}/{filename}.{ext}（contest/submit.php:31-47） | 无（比赛提交与普通提交同源） | 缺失 | 比赛代码无独立存档目录 |
| images/background/{uid}.png（func.php:406-414） | users.wallpaper + public/wallpapers/{uid}.{ext}（users.rs:87-90） | 语义迁移 | 老壁纸不会被引用（需回填字段或保留旧路径回退） |
| images/gravatar/{md5}s{size}（gravatar.php:44-59） | 无本地缓存 | 有意不移植 | |

### 2.7 submit → submissions

| 原站（cojs.sql:335-351） | 重构（0003:68-84） | 状态 | 备注 |
| --- | --- | --- | --- |
| sid | id | 已映射 | |
| pid | problem_id（index） | 已映射 | |
| uid | user_id（index） | 已映射 | |
| lang | language（默认 1，原站 0） | 已映射 | 默认值差异：原站 0=Pascal，重构 1=C |
| result text | result long_text NULL | 已映射 | 内容协议不同（字母串 → 文本，parity P0-7） |
| score | score | 已映射 | |
| memory | memory（KB） | 已映射 | 原站平均内存，重构峰值（grade_submission.rs:207） |
| accepted | accepted（0/1） | 已映射 | |
| subtime | submitted_at | 已映射 | |
| IP varchar(24) | ip varchar NULL | 已映射 | 列名大小写改名 |
| runtime | runtime（ms） | 已映射 | 原站为所有测试点总时长 |
| srcname varchar(256) | source_path | 语义迁移 | import_dump.py:316 直接把文件名塞进 path 字段（无目录前缀）→ 迁移后读文件必失败（P0-10） |

### 2.8 compbase → contest_series

| 原站（cojs.sql:61-69） | 重构（0003:86-94） | 状态 | 备注 |
| --- | --- | --- | --- |
| cbid | id | 已映射 | |
| cname varchar(24) UNIQUE | name UNIQUE | 已映射 | 24 上限丢失 |
| contains text（形如 101:102:103） | contains | 已映射 | 仍是冒号串（support.rs:36-45）；建议改 JSON 或关联表 |
| ouid | owner_id | 已映射 | |

### 2.9 comptime → contest_rounds

| 原站（cojs.sql:100-111） | 重构（0003:96-108） | 状态 | 备注 |
| --- | --- | --- | --- |
| ctid | id | 已映射 | |
| cbid | series_id（index） | 已映射 | |
| intro | intro | 已映射 | |
| starttime / endtime | start_time / end_time | 已映射 | |
| showscore | show_score | 已映射 | |
| readforce | read_force | 已映射 | 列表页未使用（parity P1-9） |
| group 1 | group_id 1 | 已映射 | 无 group 可见性判定 |

### 2.10 compscore → contest_scores

| 原站（cojs.sql:77-92） | 重构（0003:110-124） | 状态 | 备注 |
| --- | --- | --- | --- |
| csid | id | 已映射 | |
| ctid | round_id（index） | 已映射 | |
| uid | user_id（index） | 已映射 | |
| pid | problem_id（index） | 已映射 | |
| subtime | submitted_at | 已映射 | |
| lang | language | 已映射 | |
| score / result / memory / runtime | 同名 | 已映射 | result 协议同 §2.7 |
| 业务唯一键 (ctid,uid,pid) | 无唯一约束 | 差异 | 原站靠 contest/submit.php:52-60 手动 upsert；重构用 ContestScore::query().first()（submissions.rs:194-208），并发下有重复行风险 |

### 2.11 page → pages

| 原站（cojs.sql:197-207） | 重构（0003:126-138） | 状态 | 备注 |
| --- | --- | --- | --- |
| aid | id | 已映射 | |
| uid | user_id（index） | 已映射 | |
| time | posted_at | 已映射 | |
| etime | edited_at | 已映射 | |
| title varchar(200) | title（无长度限制） | 已映射 | |
| force | read_force | 已映射 | |
| group 默认 0 | group_id 默认 0 | 已映射 | 表单无入口（parity P1-11） |
| text | body | 已映射 | |

### 2.12 mail → mails

| 原站（cojs.sql:180-189） | 重构（0003:140-151 / 0007） | 状态 | 备注 |
| --- | --- | --- | --- |
| mid | id | 已映射 | |
| fromid | from_id（index） | 已映射 | |
| toid | to_id（index） | 已映射 | |
| time | sent_at | 已映射 | |
| readed | read（bool） | 已映射 | |
| title varchar(200) | title | 已映射 | 200 上限丢失 |
| msg text | body | 已映射 | 原站 utf8_bin → SQLite BINARY，区分大小写行为一致 |
| 无 | 无 (to_id,read) 复合索引 | 差异 | 未读数在每请求算（handle_inertia_requests.rs:12-20）→ 建议补索引 |

### 2.13 reply（死表）

| 原站（cojs.sql:265-275） | 结论 |
| --- | --- |
| rid / aid / author_id / time / content / status / ip，KEY author_id | 全仓无任何 SQL 引用（rg 仅命中 mail/index.php:51 的同名 JS 函数 reply()）→ 废弃表，不迁移 |

### 2.14 privilege → privileges

| 原站（cojs.sql:215-221） | 重构（0003:162-169） | 状态 | 备注 |
| --- | --- | --- | --- |
| prid | id | 已映射 | |
| uid | user_id（index） | 已映射 | |
| pri | privilege | 已映射 | 见 §5 |
| def tinyint 默认 0，注释「该权限是否可用」 | enabled bool 默认 false | 语义迁移 | 原站鉴权不用 def（getuserinfo.php:19 灌 session，有此权限用 isset，def=0 也算有权限）；重构用 enabled 过滤（handle_inertia_requests.rs:33）→ 迁移后 def=0 的行在重构里被隐藏（行为收紧） |
| 无唯一约束 | 无唯一约束 | 一致 | admin.rs:67-78 用 exists 去重 |

### 2.15 settings → settings

| 原站（cojs.sql:283-289） | 重构（0003:153-160） | 状态 | 备注 |
| --- | --- | --- | --- |
| ssid | id | 已映射 | import_dump.py:383-389 保号 |
| name varchar(24) UNIQUE | name UNIQUE | 已映射 | |
| value text | value long_text | 已映射 | |

### 2.16 grader → graders

| 原站（cojs.sql:119-126） | 重构（0004:4-15 + 0005_heartbeat:4-14） | 状态 | 备注 |
| --- | --- | --- | --- |
| grid | id | 已映射 | |
| address | address | 已映射 | 语义改为 worker 标识（可存 wsl） |
| enabled tinyint 1 | enabled bool true | 已映射 | |
| priority 1 | priority 0 | 默认值差异 | |
| memo | memo | 已映射 | |
| 无 | pid / last_heartbeat_at / last_error | 新增 | 本地 worker 生命周期（admin.rs:161-202） |
| 表数据 | 未导入 | 缺失 | import_dump.py 的 tables 列表（160-175）与 map_row（201-399）都没有 grader 分支 → 老评测机配置丢失（架构已改，可接受，验收需写清） |

### 2.17 login → login_logs

| 原站（cojs.sql:164-172） | 重构（0004:17-28） | 状态 | 备注 |
| --- | --- | --- | --- |
| lid | id | 已映射 | |
| uid | user_id（index） | 已映射 | |
| ua text | user_agent text | 已映射 | |
| ip varchar(20) | ip varchar(255) | 已映射 | |
| ltime datetime | logged_at int | 语义迁移 | datetime → unix 秒 |
| version varchar(20) | 无 | 缺失 | 原站存 cfg.dir_root + (C)（header.php:21） |
| 表数据 | 未导入 | 缺失 | import_dump.py 无 login 分支 → 登录历史丢失 |

---

## 3. 索引与唯一约束差异

| 表 | 原站索引（cojs.sql） | 重构索引 | 差异 | 建议 |
| --- | --- | --- | --- | --- |
| userinfo/users | PK uid；UNIQUE usr | PK id；UNIQUE username；UNIQUE email | email 由不唯一变唯一 | 迁移前评估重复邮箱数 |
| problem/problems | PK pid；UNIQUE probname；UNIQUE filename | PK id；UNIQUE name；UNIQUE filename | 一致 | - |
| category/categories | PK；UNIQUE cname | PK；UNIQUE name | 一致 | - |
| groups/user_groups | PK；UNIQUE gname | PK；UNIQUE name | 一致 | - |
| compbase/contest_series | PK；UNIQUE cname；KEY ouid | PK；UNIQUE name；owner_id 无索引 | 缺 owner 索引 | P2 |
| comptime/contest_rounds | PK；KEY cbid | PK；series_id index | 一致 | 加 (start_time,end_time) 索引 |
| compscore/contest_scores | PK；KEY ctid/uid/pid | PK；三列各自 index | 缺业务唯一键 | 加 UNIQUE(round_id,user_id,problem_id) |
| tag/problem_tags | PK；KEY pid/caid | PK；两列 index | 缺业务唯一键 | 加 UNIQUE(problem_id,category_id) |
| submit/submissions | PK；KEY pid/uid | PK；problem_id/user_id index | 一致 | 加 (user_id,problem_id,accepted) |
| comments | PK；KEY pid/uid | PK；problem_id/user_id index；page_id 无索引 | 缺 page_id 索引 | 加 index(page_id) |
| mail/mails | PK | PK；from_id/to_id index | 缺 (to_id,read) | 加复合索引 |
| page/pages | PK | PK；user_id index | 一致 | - |
| privilege/privileges | PK | PK；user_id index | 一致 | 加 UNIQUE(user_id,privilege) |
| settings | PK；UNIQUE name | PK；UNIQUE name | 一致 | - |
| login/login_logs | PK | PK；user_id index | 一致 | - |
| grader/graders | PK | PK | 一致 | - |

---

## 4. settings 键清单（原站 33 行种子 + 代码引用）

种子数据：docs/cojs.sql:294-334（ssid 1..33）。代码引用：全仓 $SET[...] 去重后 25 个业务键。

| 键 | 种子值/默认 | 原站使用点 | 重构版读取点 | 状态 |
| --- | --- | --- | --- | --- |
| global_sitename | CmYkRgB123 Online Grading System | header.php:60、func.php:157 | handle_inertia_requests.rs:54-57、home.rs:10-13 | 已对齐 |
| global_bulletin | 顶部公告栏 | index.php:66 | home.rs:14 | 已对齐 |
| global_head | 空 | index.php:69 | home.rs:15 | 已对齐 |
| global_index | 主页显示的内容 | index.php:72 | home.rs:16 | 已对齐 |
| global_tail | 底部公告栏 | footer.php | handle_inertia_requests.rs:66 | 已对齐 |
| global_help | 长 HTML | docs/index.php:23 | home.rs:103 | 已对齐 |
| global_about | 长 HTML | docs/index.php:8 | 无 | 缺失 |
| global_map | 空 | docs/map.php:64 | 无 | 缺失 |
| global_adminname / global_adminaddress | 作者/网址 | func.php:161-162（占位符） | 无 | 缺失（占位符替换） |
| global_constructiontime | 时间戳 HTML | func.php:163 | 无 | 缺失 |
| global_root | cogs/ | sets.php:11-14 | 无（路由取代） | 有意不移植 |
| style_pagesize | 30 | func.php:270-352 等 | support.rs:28-30 | 已对齐 |
| style_ranksize | 12 | index.php:173 | support.rs:32-34 | 已对齐 |
| style_single_ranksize | 10 | problem.php:190 | 无（硬编码 12） | 缺失 |
| style_jumptime | 0.5 | func.php:361-404 | 无（Inertia 无跳转页） | 有意不移植 |
| style_profile | cogs.css | header.php:51 | 无（前端 CSS） | 有意不移植 |
| index_problem_size | 未播种 | index.php:88 | home.rs:18 | 已对齐 |
| index_submit_size | 未播种 | index.php:103,107 | home.rs:19 | 已对齐 |
| index_submit_score | 未播种 | index.php:137 | home.rs:20 | 已对齐 |
| index_rank_icon | 未播种 | index.php:179 | 无 | 缺失（头像尺寸） |
| problem_weight / contest_weight | 3 / 3 | func.php:526-580（注意 529-530 读的是拼错的 problem_weigth/contest_weigth） | 无 | 缺失（积分算法未移植） |
| prob_deftimelimit | 1000 | editprob.php:51 | 无（表单默认 0） | 缺失 |
| prob_defmemorylimit | 未播种 | editprob.php:52 | 无 | 缺失 |
| prob_defdifficulty | 1 | editprob.php:53 | 无 | 缺失 |
| reg_eula | 协议 HTML | register.php:130 | auth.rs:92-98 | 已对齐 |
| reg_defgroup | 1 | doreg.php:38 | auth.rs:125 | 已对齐 |
| reg_readforce | 种子拼写为 reg_readfroce（cojs.sql:313） | doreg.php:38 读 reg_readforce | auth.rs:126 读 reg_readforce | 差异：原站该配置从未生效（键名不一致）→ 所有注册用户 readforce=0；迁移后若有人补了正确键，行为会变 |
| limit_regallow | 1 | register.php:4 | auth.rs:89,122 | 已对齐 |
| limit_siteopen / limit_checker / limit_memory | 1 / 0 / 131070 | 代码零引用 | 未使用 | 死配置 |
| login_log | 未播种 | dologin.php:20、header.php:22 | 无（恒写） | 差异 |
| dir_source / dir_competition / dir_databackup | 绝对路径 | compobj.php:25、contest/export.php:4 等 | 无（改为 storage/ 约定） | 有意不移植 |
| user_style | bootstrap | doreg.php:38、header.php:36 | 注册未写；默认 teal（handle_inertia_requests.rs:69-72） | 差异 |
| gravatar_server | en.gravatar.com/avatar/ | gravatar.php:54 | 无（Cravatar 直链） | 有意不移植 |

---

## 5. privilege 权限码表（privilege.inc.php:3-27 ↔ support.rs:126-152）

| 码 | 名称 | 原站是否定义 | 重构常量/使用 | 备注 |
| --- | --- | --- | --- | --- |
| 0 | 普通用户 | 是（有此权限别名） | 无常量 | 等价「已登录」 |
| 1 | 管理用户 | 是 | PRI_USER_ADMIN | need<60 时放行 |
| 2 | 超级用户 | 是 | PRI_SUPER | 全放行 |
| 11 | 修改题目 | 是 | PRI_EDIT_PROBLEM | 仅目录，无判定 |
| 12 | 查看题目 | 是 | PRI_VIEW_PROBLEM | 仅目录 |
| 13 | 查看数据 | 是 | PRI_VIEW_DATA | 仅目录 |
| 14 | 测试题目 | 是 | PRI_TEST_PROBLEM | 仅目录 |
| 15 | 修改页面 | 是 | PRI_EDIT_PAGE | 仅目录 |
| 16 | 查看页面 | 是 | 无 | catalog 有 |
| 21 | 查看代码 | 是 | PRI_VIEW_CODE | 仅目录 |
| 31 / 32 / 33 | 查看比赛 / 修改比赛 / 拥有比赛 | 是 | PRI_VIEW_CONTEST / PRI_EDIT_CONTEST / 无 | 33 在 privilege.inc.php:18 被「上传数据」重名覆盖 |
| 34 | 查看数据（第二次定义） | privilege.inc.php:19 覆盖 33 的名字 | 无 | 冲突：33/34 同值不同名 |
| 41 / 45 | 修改用户 / 查看用户 | 是 | PRI_EDIT_USER / PRI_VIEW_USER | 仅目录 |
| 42 / 43 / 44 | 分类管理 / 生成等级 / 分组管理 | 是 | catalog 有 | 仅目录 |
| 51 / 52 | 发表评论 / 管理评论 | 是 | PRI_COMMENT / 无 | 仅目录 |
| 61 | 管理评测 | 是 | PRI_MANAGE_GRADER | 仅目录 |
| 72 | 修改权限 | 是 | PRI_EDIT_PRIVILEGE | 仅目录 |
| 99 | 参数设置 | 是 | PRI_SETTINGS | 仅目录 |

结论：码表完整搬运、判定逻辑已实现，但没有任何业务代码调用（rg 仅命中 support.rs 自身与 handle_inertia_requests.rs:58-60 的导航显隐）。这是 parity 文档 P0-1 的根因。

---

## 6. 数据迁移注意（scripts/import_dump.py）

### 6.1 已做的映射

- 逐表覆盖顺序：privileges → settings → mails → pages → contest_scores → contest_rounds → contest_series → submissions → comments → problem_tags → problems → user_groups → categories → users（import_dump.py:160-175），先删后插。
- 所有 created_at/updated_at 统一填导入时刻（stamp），不做历史还原（import_dump.py:157,241 等）。
- 密码统一 bcrypt(cogs) + 原 md5 存 legacy_password（import_dump.py:156,230-231）；调试口令由 auth.rs:56 兜底。
- 重复邮箱自动加后缀（import_dump.py:136-147）以满足 users.email 唯一约束。
- uid==1 强制 is_admin=1（import_dump.py:232）。

### 6.2 已知数据丢失（必须写进迁移验收）

| 丢失项 | 证据 | 影响 | 建议 |
| --- | --- | --- | --- |
| userinfo.regtime | import_dump.py:241 用 stamp 覆盖 created_at | 用户详情页无法显示注册时间 | 新增 registered_at 整数列并回填 |
| login 全表 | import_dump.py:160-175 无 login 分支 | 登录历史为空 | 加分支：ltime datetime → unix |
| grader 全表 | 同上 | 评测机配置丢失 | 接受（架构变更），验收登记 |
| comments.aid（线上可能存在的列） | cojs.sql:43-49 无该列，但 page/page.php:64-66 读它 | 页面评论关联丢失 | 迁移前 SHOW COLUMNS 探测，存在则映射到 page_id |
| reply 表 | cojs.sql:265-275 | 数据丢弃 | 无引用，可接受 |
| 源码文件 | import_dump.py:316 只搬 srcname 字符串 | /submissions/{sid} 读不到代码（P0-10） | 见 6.3 |
| 测试数据文件 | 无迁移逻辑 | 新库 storage/app/problems/* 为空 → 全部显示 No Testdata | rsync + 重命名 {filename}{i}.in/.ans → {stem}.in/.ans |
| 壁纸图片 | 无迁移逻辑；users.wallpaper 不填 | 个人主页背景丢失 | 迁 images/background/*.png → public/wallpapers/{uid}.png 并回填字段 |
| 比赛代码 | 无迁移逻辑 | 无法复盘 | 如需，从 dir_competition 拷入并生成 submissions 行 |

### 6.3 源码路径修复（P0-10 的具体做法）

现状：submissions.source_path 被写成裸文件名（如 aplusb.cpp.1358000000），而 submissions::show 用 fs::read_to_string(path) 直接读（submissions.rs:70-74）→ 相对路径不存在，代码页空白且不报错。

修复建议（任选其一）：
1. 迁移期重写：把 source_path 规范化成 storage/app/private/source/{id}.{ext}（ext 由 language 推得，见 models/submission.rs:52-60），并批量把 dir_source/{uid}/{srcname} 拷成新路径。
2. 读取期回退：show 首读失败时按 storage/app/private/source/{sid}.{ext} 再试，仍失败则显示「源码缺失」。

---

## 7. 缺失清单（可直接转 issue）

### 7.1 缺失的表

| 表 | 影响 | 优先级 |
| --- | --- | --- |
| reply | 无（死表） | - |
| 无独立的比赛提交表 | 比赛无法区分「同题多次提交」，也不能存档比赛源码 | P1 |

### 7.2 缺失的字段

| 表 | 字段 | 原站证据 | 影响 | 优先级 |
| --- | --- | --- | --- | --- |
| users | regtime（注册时间） | cojs.sql:384 | 用户详情缺注册时间 | P1 |
| login_logs | version | cojs.sql:170 | 无法区分站点/客户端版本 | P2 |
| users | style（0/1） | cojs.sql:386 | 已被 navbar_dark 取代（等价） | - |
| problems | datacnt 无表单入口（字段存在） | cojs.sql:246 | 测试点数量不可维护 | P1 |
| problems | group 无表单入口（字段存在） | cojs.sql:253 | 题目无法限定分组 | P0 |
| pages | group 无表单入口（字段存在） | cojs.sql:204 | 页面无法限定分组 | P1 |
| contest_rounds | group 无判定（字段存在） | cojs.sql:108 | 比赛分组可见性失效 | P1 |
| submissions | 无 srcname 原值保留 | cojs.sql:347 | 迁移后无法回溯原文件 | P2 |

### 7.3 缺失的索引/约束

| 表 | 建议 | 理由 | 优先级 |
| --- | --- | --- | --- |
| submissions | INDEX(user_id, problem_id, accepted) | 是否通过图标 / 首 AC 判定（grade_submission.rs:52-61） | P1 |
| contest_scores | UNIQUE(round_id, user_id, problem_id) | 并发 upsert 去重（submissions.rs:194-208） | P1 |
| problem_tags | UNIQUE(problem_id, category_id) | 防重复打标 | P2 |
| comments | INDEX(page_id) | 页面详情查评论（pages.rs:40-45） | P2 |
| mails | INDEX(to_id, read) | 每请求未读数（handle_inertia_requests.rs:12-20） | P2 |
| contest_rounds | INDEX(start_time, end_time) | 首页/列表时间过滤 | P2 |
| privileges | UNIQUE(user_id, privilege) | 防重复赋权 | P2 |

---

## 8. 校验方法（迁移后自检）

1. 行数比对（原库 vs 新库）：userinfo/users、problem/problems、submit/submissions、tag/problem_tags、compscore/contest_scores、page/pages、mail/mails、comments、category/categories、groups/user_groups、privilege/privileges、settings。
2. 关键守恒量：
   - submissions 中 problem_id 不存在于 problems 的行数应为 0；
   - users 中 email 不含 @ 的行数应为 0（检查后缀造邮箱是否合理）；
   - MAX(problems.id) 等于原库 max(pid)（保号）；
   - COUNT(DISTINCT username) 等于 COUNT(*)。
3. 抽检：任取 10 个老 sid，比对 score/accepted/runtime/memory/submitted_at；再确认 source_path 指向的文件存在。
4. 权限：导出 privileges 联表 users，与 user/privilege.php 列表对照。
5. 回归：跑 tests/cogs_features.rs:6（语言 ID 断言）确认 0/1/2/3 未错位。

---

## 9. 附：表清单速览

| 原站 | 重构 | 标记 |
| --- | --- | --- |
| category | categories | 已映射 |
| comments | comments | 已映射 |
| compbase | contest_series | 已映射 |
| compscore | contest_scores | 已映射 |
| comptime | contest_rounds | 已映射 |
| grader | graders | 已映射（数据未导入） |
| groups | user_groups | 已映射 |
| login | login_logs | 已映射（数据未导入） |
| mail | mails | 已映射 |
| page | pages | 已映射 |
| privilege | privileges | 已映射 |
| problem | problems | 已映射 |
| reply | （无） | 不迁移 |
| settings | settings | 已映射 |
| submit | submissions | 已映射 |
| tag | problem_tags | 已映射 |
| userinfo | users | 已映射 |

