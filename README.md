# COGS-RS

> 仓库：https://github.com/kingfree/cogs-rs

**用 Rust + Vue 3 重写的 [CmYkRgB123 Online Grading System](https://github.com/kingfree/cogs)。**

> **未经完整测试与对标。** 这是一个进行中的重构实验：核心流程可运行，但仍有未覆盖的边界与未移植功能，请勿直接用于正式比赛或生产环境。

**自豪地采用 [Laravel Rust](https://github.com/laravel/rust)。**

## 这是什么

COGS（CmYkRgB123 Online Grading System）是 ByVoid 与 Kingfree 在 2008–2012 年打造的 OI 在线评测系统。COGS-RS 保留原站的文件 IO 评测模型、权限位、分组与赛事语义，用现代工程栈重写：

| 层 | 实现 |
| --- | --- |
| 后端 | Rust 2024 · Laravel for Rust 0.1 · SQLite |
| 前端 | Vue 3 · TypeScript · Inertia · Vite · Tailwind CSS v4 |
| 内容 | Markdown（历史 HTML 兜底）· KaTeX · highlight.js |
| 编辑 | CodeMirror 6（C / C++ / Python / Pascal） |
| 语言 | OpenCC 简繁切换（偏好记录在浏览器） |
| 评测 | 文件 IO · 逐点字母协议 · 插件 0/1/2/3/4 |

## 快速开始

```powershell
# 1. 依赖：Rust 1.99+、Bun、Python 3（可选 g++/gcc/fpc）
cargo run -- migrate
cargo run -- cogs:import   # 可选：导入 2012 备份（会把业务表重建为原站数据）
bun install
bun run build
cargo run                  # 终端 1：Web 服务
cargo run -- queue:work    # 终端 2：评测队列
```

打开 http://127.0.0.1:8000。

- 导入用户沿用原用户名，初始口令 `cogs`（兼容原 MD5 并自动升级 bcrypt）。
- 管理员：`root`；权限位与原站一致。
- 测试数据：`storage/app/problems/{filename}/` 下任意 `X.in` 配 `X.out`/`X.ans`。
- 旧源码、测试数据、壁纸与比赛代码不在 2012 备份中，老提交会显示“源码缺失”。

## 测试

```powershell
cargo test                 # 39 项：导入器、认证、权限、赛事、评测协议、路由与纯函数
bun run types:check
bun run check
bun run build
```

测试使用内存 SQLite，在应用启动钩子里执行迁移；不会触碰 `storage/app/private` 等真实开发数据。

## 性能基准

```powershell
cargo bench --bench perf   # 纯函数微基准 + 播种 200 题 / 1000 提交后的路由端到端延迟
```

## 发布

推送 `v*` 标签会触发 `.github/workflows/release.yml`：构建前端资源与 release 二进制，打包
`cogs-<tag>-linux-x86_64.tar.gz`（含 `resources/views`、`public/`、`storage/` 骨架与 `.env.example`），
跑一遍迁移 + 启动冒烟测试后发布到 GitHub Releases。解包后：

```bash
tar -xzf cogs-<tag>-linux-x86_64.tar.gz && cd cogs-<tag>-linux-x86_64
cp .env.example .env
./cogs key:generate     # 必须：没有 APP_KEY 时页面返回 500
./cogs migrate          # 必须：默认 APP_ENV=production 会拒绝迁移
./cogs                  # Web 服务；另开终端 ./cogs queue:work 跑评测队列
```

## 文档

- [docs/SPEC.md](docs/SPEC.md) — 人类与 Agent 可读的项目规格：领域模型、权限、路由、评测协议、约束与验收。
- [docs/refactor-report.md](docs/refactor-report.md) — 重构报告：对标差距、实现、UI、验证与已知差距。
- [docs/upstream-parity.md](docs/upstream-parity.md) / [docs/upstream-schema.md](docs/upstream-schema.md) — 原站行为与数据库对照。
- [docs/ui-design.md](docs/ui-design.md) — Modern Editorial Console 设计系统。

## 隐私与数据

- 仓库不包含数据库、用户上传图片、壁纸、旧站源码/测试数据；这些路径已在 `.gitignore` 中排除。
- 本次重构删除了 `public/images` 等用户上传资源；旧题面中的图片链接可能失效。
- 测试通过 `COGS_SOURCE_DIR` 指向临时目录，清理测试不会删除真实源码。

## 已知差距

- 多测试点 zip 答案、plugin -1 交互式评测、部分分 P 未实现。
- 不是生产级沙箱；无登录/注册频率限制；导入用户仍使用统一初始口令。
- 比赛列表筛选仍在前端对当前页生效；后台参数设置仍是原始键值编辑。
- 未做完整浏览器矩阵、压力测试与安全审计。

## 致谢

- 原作：[kingfree/cogs](https://github.com/kingfree/cogs)（ByVoid / Kingfree）。
- 框架：[Laravel for Rust](https://github.com/laravel/rust)。
- 设计参考：`ui-ux-pro-max-skill`、`taste-skill`（规则来源见设计文档）。

## License

MIT。见 [LICENSE.md](LICENSE.md)。