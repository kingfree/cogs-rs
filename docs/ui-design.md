# COGS UI 设计规范 · Modern Editorial Console

> 版本 1.0 · 适用：COGS 在线评测站（Vue 3 + TypeScript + Tailwind v4 + Inertia）
> 权威实现：<code>resources/css/app.css</code>、<code>resources/js/components/ui/</code>、<code>resources/js/layouts/AppLayout.vue</code>

## 0. 设计方向

**一句话：像一份排版严谨的技术刊物，而不是一张后台表格。** 信息密度保留 OJ 的专业效率，用暖纸底色、发丝线、克制的青绿强调色和清晰的字号阶梯建立呼吸感；所有交互状态都明确、键盘可达、暗色模式与浅色模式同权。

目标不是“好看的特效页”，而是让用户连续做三件事时不累：找题、看记录、管数据。

## 1. 设计原则

1. **信息优先，装饰退后。** 一屏内先给数据、状态和下一步动作；不使用大面积渐变、玻璃拟态、装饰插画、持续动画。
2. **一个系统。** 一套按钮、一种卡片、一套圆角、一种链接样式、一条发丝线。页面之间只允许排版节奏变化，不允许重新发明组件。
3. **编辑式层级。** 暖纸底、近黑墨色、衬线字只用于品牌字标；正文靠字号、字重、留白和 1px 线建立层级，而不是靠彩色块。
4. **单一强调色。** 青绿（<code>#0f6b66</code>）只出现在主操作、链接、选中态、焦点环和少量状态标记上；一屏占比不超过约 5%。
5. **状态必须可读。** hover / active / focus / disabled / loading / error 各有明确视觉差；焦点环永不隐藏、永不做动画。
6. **可访问性与暗色模式是一等公民。** 正文对比度 ≥ 4.5:1，非文本控件与焦点指示 ≥ 3:1；键盘顺序与视觉顺序一致；<code>prefers-reduced-motion</code> 下所有位移退化为瞬时状态。
7. **动效只解释状态。** 只做 90–200ms 的反馈与进出场；不做滚动揭示、视差、自动轮播、无限脉冲。

## 2. 参考来源与取舍

### 2.1 直接采用的规则

| 规则 | 来源 | 在本项目中的落点 |
| --- | --- | --- |
| 可访问性优先（对比度、焦点、键盘、标签） | <code>ui-ux-pro-max/SKILL.md</code> §Rule Categories by Priority 第 1 类 Accessibility（CRITICAL） | 全站焦点环、跳转链接、表单标签、图标按钮命名 |
| 正常文本 4.5:1、大字 3:1；非文本控件 3:1 | <code>ui-ux-pro-max/references/quick-reference.md</code> §1 <code>color-contrast</code>、§6 <code>color-accessible-pairs</code> | 全部语义色 token；暗色单独校准 |
| 可见焦点环 2–4px；焦点不被 sticky 元素遮挡 | 同上 §1 <code>focus-states</code>、<code>focus-not-obscured</code> | <code>:focus-visible { outline: 2px solid var(--cogs-focus); outline-offset: 2px }</code> |
| 图标按钮必须有可访问名称；装饰图标从无障碍树隐藏 | 同上 §1 <code>aria-labels</code>、<code>icon-context</code>；<code>pro-rules.md</code> Icons 表 | <code>Icon.vue</code> 的 <code>label</code> 属性；所有 icon-only 按钮带 <code>aria-label</code> |
| 不用 emoji 当结构图标，统一 SVG | <code>quick-reference.md</code> §4 <code>no-emoji-icons</code>；<code>pro-rules.md</code> Icons 表 | <code>Icon.vue</code> 24×24 线性图标，stroke 1.75 |
| 语义色 token，不在组件里写死 hex | <code>design-system/references/semantic-tokens.md</code>；§6 <code>color-semantic</code> | 三层 token，组件只引用 <code>--cogs-*</code> |
| 三层 token：primitive → semantic → component | <code>design-system/references/token-architecture.md</code> | <code>:root</code> 原语值 → 语义别名 → 组件类；<code>@theme inline</code> 映射到 Tailwind |
| 按钮尺寸/变体/状态表；表格对齐与行高 | <code>design-system/references/component-specs.md</code> Button、Table 两节 | 按钮 28/34/40px；表格数字列右对齐、文本列左对齐 |
| 焦点环 2px + 2px offset；禁用态 50% 且语义化 | <code>design-system/references/states-and-variants.md</code> Focus Ring Spec / Disabled States | <code>.btn:disabled</code>、<code>aria-disabled</code>、焦点环规格 |
| 间距 4/8/12/16/24/32/48/64 的节奏 | <code>taste-skill/references/system.md</code> Base 的 spacing scale；<code>quick-reference.md</code> §5 <code>spacing-scale</code> | 组件内边距与页面纵向节奏只用这套值 |
| 正文 16px、行高 1.5–1.8、阅读宽度约 62–72 字符 | <code>taste-skill/references/system.md</code> Type；<code>quick-reference.md</code> §6 <code>line-height</code>、<code>line-length</code> | <code>.prose-cogs</code> 正文 15px/1.75、最大 72ch；长文页面用 16px |
| 数据列、价格、计时使用 tabular-nums | <code>quick-reference.md</code> §6 <code>number-tabular</code> | <code>.cogs-table</code>、分页、计数、徽章数字统一等宽数字 |
| 弹窗焦点：打开移入、Tab 循环、Esc 关闭、关闭归还焦点 | <code>quick-reference.md</code> §8 <code>dialog-focus</code>（WAI-ARIA APG） | <code>Dialog.vue</code> 的焦点陷阱与焦点归还 |
| Toast 3–5 秒自动消失、不抢焦点、<code>aria-live="polite"</code> | <code>quick-reference.md</code> §8 <code>toast-dismiss</code>、<code>toast-accessibility</code> | <code>Toast.vue</code> 默认 4000ms，<code>role="status"</code> |
| 列表空状态要有说明和下一步动作 | <code>quick-reference.md</code> §8 <code>empty-states</code>、§10 <code>empty-data-state</code> | <code>EmptyState.vue</code>、<code>DataTable</code> 空行 |
| 排序表格用 <code>aria-sort</code> 表示当前方向 | <code>quick-reference.md</code> §10 <code>sortable-table</code> | <code>DataTable</code> 可排序表头 |
| 大屏用侧边栏，小屏用抽屉/顶栏 | <code>quick-reference.md</code> §9 <code>adaptive-navigation</code> | <code>AppLayout</code> ≥1024 左侧栏，&lt;1024 抽屉 |
| 当前页在导航中有明确高亮；3 层以上用面包屑 | <code>quick-reference.md</code> §9 <code>nav-state-active</code>、<code>breadcrumb-web</code> | 侧栏 <code>aria-current="page"</code> + 顶栏面包屑 |
| 动效 token、缓动、退出快于进入、只动 transform/opacity | <code>taste-skill/references/motion.md</code> Tokens、The hover layer、Never | 120/160/200ms；<code>cubic-bezier(.2,.8,.2,1)</code>；不做宽高动画 |
| <code>prefers-reduced-motion</code> 下有终态、不隐藏内容 | <code>motion.md</code> Reduced motion；<code>quick-reference.md</code> §1 <code>reduced-motion</code> | 全局 reduced-motion 降级；焦点/内容不依赖动画 |
| 键盘检查：可访问名称、alt、字段标签、标题层级、tabindex、焦点环、菜单状态 | <code>taste-skill/references/gate.md</code> “Keyboard and head” 一节 | 交付前逐项自检（见 §10） |
| 一套按钮/卡片/圆角/链接；不做第二种视觉语言 | <code>taste-skill/SKILL.md</code> House rules、Checklist “One system”；<code>system.md</code> 开头 | 组件类与 token 的单一来源 |

### 2.2 有意的偏离

- **数据密度高于营销站。** <code>taste-skill</code> 要求正文 16px、每屏 60–80 词，本项目是 OJ 控制台：表格正文 13px、UI 基础 14px、长文阅读区 15–16px。理由：一屏要比较题目/记录的多列数值；把表格做成 16px 会直接牺牲可用性。
- **不做 hero 入场、滚动揭示、dealt moments、循环动效。** 那些规则服务于品牌官网；OJ 的高频用户每次刷新都要重新看一遍入场，属于干扰。
- **不引入在线字体。** 离线环境，中文优先使用系统中文字体栈；衬线只用于品牌字标，避免首屏字体闪烁。
- **蓝/经典主题只改强调色。** 导航、卡片、表格保持同一套中性色，避免“换主题就换一套 UI”。

## 3. 色彩 Token

### 3.1 三层结构

    Primitive（原语）      --cogs-teal-700、--cogs-paper-50 …（少量，直接写在 :root）
    Semantic（语义）       --cogs-bg、--cogs-surface、--cogs-ink、--cogs-accent …
    Component（组件）      .btn、.card、.cogs-table 等只消费语义变量

来源：<code>design-system/references/token-architecture.md</code>。暗色只覆盖语义层，不复制组件。

### 3.2 Light / Dark 语义色

| Token | Light | Dark | 用途 |
| --- | --- | --- | --- |
| <code>--cogs-bg</code> | #f6f5f1 | #101615 | 页面底色（暖纸 / 墨绿黑） |
| <code>--cogs-surface</code> | #ffffff | #171e1d | 卡片、面板、输入框 |
| <code>--cogs-surface-2</code> | #f0efea | #1d2625 | 表头、次级底、hover 底 |
| <code>--cogs-surface-3</code> | #e6e4dd | #263230 | 选中底、骨架屏深色段 |
| <code>--cogs-ink</code> | #1a1f1e | #e9edeb | 主文本、标题 |
| <code>--cogs-muted</code> | #5b6663 | #a6b2af | 次级文本、描述、表头 |
| <code>--cogs-faint</code> | #65706c | #85918e | 占位符、辅助说明、弱化 meta |
| <code>--cogs-line</code> | #dedcd5 | #293533 | 发丝线、卡片边框、分隔 |
| <code>--cogs-line-strong</code> | #b8b4a8 | #3b4946 | 输入框/次级按钮边框 |
| <code>--cogs-accent</code> | #0f6b66 | #5fc6bb | 主操作、链接、选中、焦点 |
| <code>--cogs-accent-hover</code> | #0b5753 | #7ad7cc | 主按钮 hover |
| <code>--cogs-accent-soft</code> | #e3efec | #122f2c | 选中导航底、徽章底 |
| <code>--cogs-accent-line</code> | #b6d7d1 | #24514b | 强调色描边 |
| <code>--cogs-on-accent</code> | #ffffff | #07211e | 强调色上的文字 |
| <code>--cogs-focus</code> | #0f6b66 | #7ad7cc | 焦点环 |

### 3.3 语义状态色

| Token | Light | Dark | 用途 |
| --- | --- | --- | --- |
| <code>--cogs-success</code> / <code>-soft</code> / <code>-line</code> | #1f7a4d / #e6f3ec / #b6dcc6 | #7bd6a4 / #112a1e / #235139 | 通过、已结束、成功提示 |
| <code>--cogs-warn</code> / <code>-soft</code> / <code>-line</code> | #8a5200 / #fbf1df / #ebd2a7 | #eac07a / #2b2314 / #4e3f22 | 进行中、待审核、警告 |
| <code>--cogs-danger</code> / <code>-soft</code> / <code>-line</code> | #b3261e / #fbe9e7 / #eec3be | #ff9d94 / #331b18 / #57302b | 失败、删除、错误 |
| <code>--cogs-on-danger</code> | #ffffff | #23100e | 危险色上的文字 |
| <code>--cogs-info</code> / <code>-soft</code> / <code>-line</code> | #1d5f8a / #e6f0f7 / #bcd6e6 | #8ccbf0 / #11262f / #264858 | 普通提示、未开始 |

状态色不得单独承担语义：必须同时有文字、图标或形状（<code>quick-reference.md</code> §1 <code>color-not-only</code>、§6 <code>color-not-decorative-only</code>）。

### 3.4 主题变体

| <code>html[data-style]</code> | 行为 |
| --- | --- |
| <code>teal</code>（默认） | 青绿强调色 |
| <code>dark</code> | 覆盖全部语义色，<code>color-scheme: dark</code> |
| <code>blue</code> | 只替换 accent 系（蓝 #1d4ed8），中性色与布局不变 |
| <code>classic</code> | 只替换 accent 系（近黑 #2f3437），中性色与布局不变 |

来源：需求约束 + <code>design-system</code> 的语义层主题切换思想（<code>semantic-tokens.md</code> Dark Mode Overrides）。

### 3.5 使用规则

- 组件内**只允许**写 <code>var(--cogs-…)</code> 或语义工具类，禁止 <code>#0f6b66</code> 这类原语 hex。
- 页面背景用 <code>bg-canvas</code>，卡片用 <code>bg-surface</code>，表头/次级底用 <code>bg-surface-2</code>；不要反向使用。
- 一屏只保留一个主按钮；次按钮用 outline/ghost；危险按钮单独放置并明确文案。
- 强调色文字在浅色底上 ≥ 4.5:1；深色底上使用亮青绿。焦点环与底色 ≥ 3:1。

## 4. 字体与字号

### 4.1 字体栈

| 用途 | 栈 |
| --- | --- |
| 正文 / UI | PingFang SC, Hiragino Sans GB, Microsoft YaHei, Noto Sans CJK SC, Source Han Sans SC, ui-sans-serif, system-ui, sans-serif |
| 品牌字标 / 编辑感标题 | Source Han Serif SC, Noto Serif CJK SC, Songti SC, STSong, Georgia, serif |
| 代码 / 数字 / kbd | JetBrains Mono, SFMono-Regular, Consolas, Liberation Mono, Menlo, monospace |

中文优先，英文与数字回落到系统 UI 字体；不加载网络字体。

### 4.2 字号阶梯

| 层级 | 字号 / 行高 | 字重 | 用法 |
| --- | --- | --- | --- |
| 品牌字标 | 17 / 1.2 | 600 | 侧栏顶部，仅用衬线 |
| 页面标题 | 22 / 1.25 | 600 | <code>PageHeader</code> / 页面 h1 |
| 区块标题 | 17 / 1.35 | 600 | 卡片标题、详情小节 |
| UI 正文 | 14 / 1.6 | 400 | 表单、按钮、导航、说明 |
| 表格正文 | 13 / 1.5 | 400 | 数据行；数字列 <code>tabular-nums</code> |
| 标签 / meta | 12 / 1.5 | 500 | 表头、字段标签、徽章 |
| 装饰性 micro | 11 / 1.4 | 500 | kbd、品牌副标、计数；不用于正文 |
| 长文阅读 | 15–16 / 1.75 | 400 | <code>.prose-cogs</code>、题面、公告 |

规则：

- 正文不使用 11px 以下字号；11px 只用于非关键的装饰性 micro 文本。
- 标题用 <code>text-wrap: balance</code>，段落用 <code>text-wrap: pretty</code>；中文正文不额外加字距。
- 表格、分数、用时、内存、计数统一 <code>font-variant-numeric: tabular-nums</code>，避免数字跳动。
- 阅读宽度：<code>.prose-cogs</code> 最大 72ch；详情页正文列不超过 72ch。

来源：<code>taste-skill/references/system.md</code> Type（16px 阅读文本、13px 标签、不得小于 13px）与 <code>layout-v4.md</code> §5；数据密集场景按 §2.2 的偏离说明降为 13–14px。

## 5. 间距、圆角、阴影、边框

### 5.1 间距

4px 基准：4 / 8 / 12 / 16 / 20 / 24 / 32 / 40 / 48 / 64。

| 场景 | 值 |
| --- | --- |
| 组件内边距（按钮/输入） | 6–14px 横向、5–10px 纵向 |
| 卡片内边距 | 16–20px（<code>card-body</code> 16/18） |
| 卡片之间 | 16px（移动）/ 20–24px（桌面） |
| 页面横向 gutter | 16px（&lt;640）/ 24px（≥640）/ 32px（≥1024） |
| 页面纵向 | 顶部 22–28px，底部 40–56px |
| 区块之间 | 24–32px；不要用 8px 硬隔开两个不同层级 |

来源：<code>system.md</code> Base（4–128 的 spacing scale）、<code>quick-reference.md</code> §5 <code>spacing-scale</code>。

### 5.2 圆角

| Token | 值 | 用途 |
| --- | --- | --- |
| <code>--cogs-radius-sm</code> | 6px | 小按钮、分页、kbd、代码 |
| <code>--cogs-radius-md</code> | 9px | 标准按钮、输入、下拉、Toast |
| <code>--cogs-radius-lg</code> | 13px | 卡片、面板、对话框 |
| <code>--cogs-radius-xl</code> | 18px | 大容器；当前未用 |

全站只使用这一套圆角；不要再出现 <code>rounded-xl</code> 与 <code>rounded-2xl</code> 混用（页面迁移时统一替换）。

### 5.3 阴影与边框

- **默认无阴影。** 层级靠 1px 发丝线 + 表面色差建立；这是控制台，不是浮层展览。
- <code>--cogs-shadow-sm</code>：仅卡片/输入等极轻的贴合感；<code>--cogs-shadow-md</code>：下拉、弹出层；<code>--cogs-shadow-lg</code>：对话框、移动抽屉。
- 边框：<code>--cogs-line</code> 用于分隔与卡片；<code>--cogs-line-strong</code> 用于需要明确边界的控件。
- 禁止内阴影、发光、彩色阴影、双边框。

## 6. 动效

### 6.1 Token

| Token | 值 | 用途 |
| --- | --- | --- |
| <code>--cogs-duration-fast</code> | 120ms | hover、颜色、边框 |
| <code>--cogs-duration</code> | 160ms | 下拉、Toast、抽屉 |
| <code>--cogs-duration-slow</code> | 200ms | 对话框、面板 |
| <code>--cogs-duration-press</code> | 90ms | 按钮按下下沉 1px |
| 缓动 | cubic-bezier(0.2, 0.8, 0.2, 1) | 所有 UI 过渡 |

### 6.2 规则

- 只动 <code>transform</code>、<code>opacity</code> 和颜色；不动 <code>width/height/top/left/margin/padding</code>。
- 不做弹跳、回弹、overshoot；不做持续背景动画、呼吸灯、滚动揭示、视差、自动轮播。
- 焦点环**不做过渡**，出现即完整。
- <code>prefers-reduced-motion: reduce</code> 下：过渡时长归零，hover/active 位移与进出场位移置为 none，动画只保留终态；加载 spinner 改为静态图标 + <code>aria-busy</code>；不隐藏任何内容。
- 加载态用骨架屏（<code>.skeleton</code>）或按钮内 spinner；骨架屏是唯一允许的持续动画，且只在加载期间存在。

来源：<code>taste-skill/references/motion.md</code> Tokens / Reduced motion / Never；<code>quick-reference.md</code> §7 <code>duration-timing</code>、<code>transform-performance</code>、<code>easing</code>、<code>exit-faster-than-enter</code>。


### 6.3 动效清单

| 场景 | 进入 | 退出 | 属性 |
| --- | --- | --- | --- |
| 页面切换 | 160ms，透明度 + 上移 4px | 120ms，透明度 + 上移 2px | opacity / transform，key 为 <code>page.url</code> |
| Button | hover 上移 1px（仅精确指针） | active 下沉 1px | transform |
| Toast | 160ms，上移 8px | 120ms，下移 8px | opacity / transform |
| Dialog | 160ms，上移 6px + scale 0.99 | 120ms，反向 | opacity / transform |
| Dropdown | 120ms，下移 4px | 120ms，反向 | opacity / transform |
| Tabs 指示条 | 160ms，translate + scaleX | — | transform |
| Tabs 面板 | 160ms，上移 2px | 120ms，上移 2px | opacity / transform |
| Alert | 160ms，上移 2px | 120ms（dismissible 点击） | opacity / transform |
| 输入框 focus | 120ms | — | border-color / box-shadow |
| 骨架屏 | 1.6s 循环渐变 | — | background-position |

### 6.4 页面过渡

Inertia 路由变化时，<code>AppLayout</code> 用 Vue <code>Transition</code> 包住页面内容，并以 <code>page.url</code> 作为 key：

    <Transition name="page" mode="out-in" appear>
        <div :key="page.url" class="page-view">
            <slot />
        </div>
    </Transition>

实现要点：

- 只改变 <code>opacity</code> 与 <code>transform</code>，不改变高度、边距或定位，因此不会触发布局跳动。
- 进入 160ms、退出 120ms；退出快于进入，符合 <code>motion.md</code> 的退出节奏。
- <code>AppLayout</code> 目前随 Inertia 页面组件重建，所以实际体验为每次导航的“进入过渡”；如果后续改为持久布局（页面级 layout），同一段代码会自动获得旧页面的退出过渡，不需要改页面。
- <code>prefers-reduced-motion: reduce</code> 下过渡时长归零，页面直接显示终态。

## 7. 组件规格

组件目录：<code>resources/js/components/ui/</code>。全部为 Vue 3 <code>&lt;script setup lang="ts"&gt;</code>，无第三方依赖，图标由内联 SVG 提供。

### 7.1 通用规则

- 所有交互组件必须支持 <code>v-model</code>（适用时）、<code>disabled</code>、键盘操作与 <code>aria-*</code>。
- 原生属性通过 <code>$attrs</code> 落到真正的控件上（Input/Select/Textarea 已关闭默认继承并显式转发）。
- 组件内不写死颜色；状态差异由 token 驱动。
- 一个页面只允许一个主按钮；危险操作使用 <code>variant="danger"</code> 并单独放置。

### 7.2 Button

| Prop | 类型 | 默认 | 说明 |
| --- | --- | --- | --- |
| <code>variant</code> | primary / secondary / ghost / danger / link | secondary | 主、次、弱、危险、文字 |
| <code>size</code> | sm / md / lg / icon | md | 28 / 34 / 40 / 34px |
| <code>type</code> | button / submit / reset | button | 原生类型 |
| <code>disabled</code> | boolean | false | 原生禁用 |
| <code>loading</code> | boolean | false | 显示 spinner，设置 <code>aria-busy</code>，阻止点击 |
| <code>block</code> | boolean | false | 撑满父容器 |
| <code>icon</code> | string | — | 前置图标名 |

事件：<code>click</code>。插槽：默认（按钮文字）。
状态：hover 变深/变浅、active 下沉 1px、focus-visible 2px 外环、disabled 48% 透明度且不响应。
无障碍：icon-only 必须给 <code>aria-label</code>；loading 时保留原文字，避免宽度跳动。

    <Button variant="primary" icon="plus" @click="create">新建题目</Button>
    <Button variant="secondary" :loading="saving">保存</Button>
    <Button variant="danger" icon="logout">退出登录</Button>

### 7.3 Card

| Prop | 类型 | 默认 | 说明 |
| --- | --- | --- | --- |
| <code>title</code> | string | — | 卡片标题 |
| <code>description</code> | string | — | 标题下说明 |
| <code>padding</code> | none / sm / md | md | 内容区内边距 |
| <code>as</code> | string | section | 根元素标签 |

插槽：<code>header</code>、<code>actions</code>、默认、<code>footer</code>。
规则：卡片不嵌套卡片；表格型内容优先用 <code>DataTable</code>（自带容器），不要再套 Card 形成双边框。

    <Card title="最新题目" description="最近更新的 8 道题">
        <template #actions><Button variant="ghost" size="sm">全部</Button></template>
        ...
    </Card>

### 7.4 PageHeader

| Prop | 类型 | 说明 |
| --- | --- | --- |
| <code>title</code> | string | 页面 h1 |
| <code>description</code> | string | 一句话说明 |
| <code>eyebrow</code> | string | 标题上方的 mono 小标签 |

插槽：<code>actions</code>（右侧操作）、<code>meta</code>（标题下的额外信息）。

    <PageHeader title="题目" description="按难度、标签和通过率检索题库">
        <template #actions><Button variant="primary" icon="plus">新建题目</Button></template>
    </PageHeader>

### 7.5 Field

| Prop | 类型 | 说明 |
| --- | --- | --- |
| <code>label</code> | string | 可见标签（必填） |
| <code>hint</code> | string | 辅助说明 |
| <code>error</code> | string | 错误信息；存在时自动 <code>aria-invalid</code> 并关联 |
| <code>required</code> | boolean | 显示星号并给控件 required |
| <code>id</code> | string | 覆盖自动生成的 id |

插槽：默认，提供 <code>id / described-by / invalid</code>；通常直接放 Input/Select/Textarea 即可，Field 通过 provide 自动接线。
规则：标签必须可见，不能只用 placeholder 当标签（<code>quick-reference.md</code> §8 <code>input-labels</code>）。

### 7.6 Input

| Prop | 类型 | 说明 |
| --- | --- | --- |
| <code>modelValue</code> | string / number / null | v-model |
| <code>type</code> | string | text / email / password / search … |
| <code>size</code> | sm / md | 28 / 34px（移动端 40px） |
| <code>disabled</code> / <code>invalid</code> | boolean | 状态 |
| <code>name</code> / <code>placeholder</code> / <code>autocomplete</code> | string | 原生属性 |

事件：<code>update:modelValue</code>（字符串）。密码类型自带显示/隐藏按钮（<code>aria-pressed</code>）。
无障碍：自动读取 Field 的 id、<code>aria-describedby</code>、<code>aria-invalid</code>。

    <Field label="用户名" :error="errors.username">
        <Input name="username" autocomplete="username" />
    </Field>

### 7.7 Select

| Prop | 类型 | 说明 |
| --- | --- | --- |
| <code>modelValue</code> | string / number / null | v-model |
| <code>options</code> | {label,value,disabled}[] | 选项 |
| <code>placeholder</code> | string | 空选项文案 |
| <code>size</code> / <code>disabled</code> / <code>invalid</code> | — | 状态 |

事件：<code>update:modelValue</code>（字符串）。也可用默认插槽写原生 <code>&lt;option&gt;</code>。
注意：原生 select 的值本质是字符串；数字筛选条件在提交前转换。

### 7.8 Textarea

<code>modelValue</code>、<code>rows</code>（默认 4）、<code>disabled</code>、<code>invalid</code>、<code>name</code>、<code>placeholder</code>；事件 <code>update:modelValue</code>。移动端最小高度 40px。

### 7.9 Badge

| Prop | 类型 | 默认 | 说明 |
| --- | --- | --- | --- |
| <code>variant</code> | neutral / accent / success / warn / danger / info / outline | neutral | 语义 |
| <code>size</code> | sm / md | md | 18 / 21px |
| <code>dot</code> | boolean | false | 前置小圆点 |

规则：状态徽章必须有文字，颜色不能是唯一信息；数字使用等宽数字。

    <Badge variant="success" dot>通过</Badge>
    <Badge variant="warn">进行中</Badge>

### 7.10 DataTable

| Prop | 类型 | 默认 | 说明 |
| --- | --- | --- | --- |
| <code>columns</code> | Column[] | — | key / label / align / width / sortable / class |
| <code>rows</code> | T[] | — | 行数据 |
| <code>rowKey</code> | keyof T \| (row,index) => string | 索引 | 稳定 key |
| <code>loading</code> | boolean | false | 5 行骨架屏 |
| <code>emptyTitle</code> / <code>emptyDescription</code> | string | 暂无数据 | 空状态 |
| <code>caption</code> | string | — | 表格可访问名称（sr-only） |
| <code>stickyHeader</code> / <code>dense</code> | boolean | false | 表头吸附 / 紧凑行 |
| <code>sortKey</code> / <code>sortDirection</code> | string / asc\|desc | — | 受控排序 |

事件：<code>sort-change</code>，载荷 <code>{ key, direction }</code>。
插槽：<code>cell-&lt;key&gt;</code>，提供 <code>{ row, value, index }</code>。
无障碍：可排序表头自动设置 <code>aria-sort</code>，内部按钮可键盘触发；表头 <code>scope="col"</code>。
移动端：表格容器横向滚动；不要把关键操作只放在最右列（用户可能看不到）。

    const columns = [
        { key: 'id', label: 'PID', width: '80px' },
        { key: 'name', label: '标题' },
        { key: 'acceptCount', label: '通过', align: 'right' as const, sortable: true },
    ];
    const rows = [{ id: 1075, name: '最短路径问题', acceptCount: 1 }];

    <DataTable :columns="columns" :rows="rows" row-key="id" :sort-key="sort" sort-direction="desc" />

### 7.11 EmptyState

Props：<code>title</code>、<code>description</code>、<code>icon</code>（默认 inbox）、<code>compact</code>。默认插槽放操作。
规则：说明“为什么空 + 能做什么”，不要只写“暂无数据”；空状态不隐藏筛选条件。

### 7.12 Alert

| Prop | 类型 | 说明 |
| --- | --- | --- |
| <code>variant</code> | info / success / warn / danger | 语义与图标 |
| <code>title</code> | string | 可选标题 |
| <code>dismissible</code> | boolean | 显示关闭按钮 |
| <code>icon</code> | string | 覆盖默认图标 |

事件：<code>dismiss</code>。<code>danger</code> 使用 <code>role="alert"</code>，其余使用 <code>role="status"</code>。正文必须包含恢复路径（重试、编辑、联系管理员）。动效：出现 160ms 淡入 + 上移 2px；dismissible 点击后先 120ms 退出，再 emit <code>dismiss</code>；父级直接条件移除时即时卸载。reduced-motion 下瞬时。

### 7.13 Dialog

| Prop | 类型 | 默认 | 说明 |
| --- | --- | --- | --- |
| <code>modelValue</code> | boolean | — | 开关（v-model） |
| <code>title</code> / <code>description</code> | string | — | 标题/说明；标题强烈建议提供 |
| <code>size</code> | sm / md / lg / xl | md | 380 / 512 / 640 / 780px |
| <code>closeOnEsc</code> / <code>closeOnBackdrop</code> | boolean | true | 关闭策略 |

事件：<code>update:modelValue</code>、<code>close</code>、<code>opened</code>、<code>closed</code>。
插槽：默认（正文）、<code>footer</code>（提供 <code>close</code>）。
行为：Teleport 到 body；打开时锁定页面滚动并聚焦第一个可聚焦元素；Tab 在内部循环；Esc 关闭；关闭后焦点回到触发者；<code>aria-modal="true"</code>。动效：进入 160ms、退出 120ms，只动 opacity/transform。
规则：破坏性操作必须二次确认；对话框不用于主导航（<code>quick-reference.md</code> §9 <code>modal-vs-navigation</code>）。

    <Dialog v-model="confirmOpen" title="删除题目" description="此操作不可撤销。" size="sm">
        确定删除 P1075 吗？
        <template #footer="{ close }">
            <Button variant="secondary" @click="close">取消</Button>
            <Button variant="danger" @click="remove">删除</Button>
        </template>
    </Dialog>

### 7.14 Tabs

| Prop | 类型 | 说明 |
| --- | --- | --- |
| <code>modelValue</code> | string | 当前 tab id |
| <code>tabs</code> | {id,label,disabled,count}[] | 标签项 |
| <code>ariaLabel</code> | string | tablist 名称 |

事件：<code>update:modelValue</code>。插槽：<code>panel-&lt;id&gt;</code>（只渲染当前面板）。
键盘：左右/上下方向键移动，Home/End 到首尾；roving tabindex；<code>aria-selected</code>、<code>aria-controls</code>、<code>role="tabpanel"</code>。
动效：活动标签下的 2px 指示条用 <code>translateX + scaleX</code> 滑动（160ms），面板切换 160ms 进入 / 120ms 退出；不改变标签宽度。
规则：标签页用于同层内容切换，不用于分步表单（分步用进度条/步骤条）。

    <Tabs v-model="tab" :tabs="[{ id: 'all', label: '全部' }, { id: 'mine', label: '我的', count: 3 }]">
        <template #panel-all>...</template>
        <template #panel-mine>...</template>
    </Tabs>

### 7.15 Dropdown

| Prop | 类型 | 默认 | 说明 |
| --- | --- | --- | --- |
| <code>align</code> | start / end | start | 菜单对齐 |
| <code>width</code> | string | — | 额外宽度类，如 w-60 |
| <code>disabled</code> | boolean | false | 禁用 |
| <code>label</code> | string | — | 菜单 aria-label |

插槽：<code>trigger</code>（提供 <code>open / toggle / triggerId / menuId / expanded</code>）、默认（提供 <code>close</code>）。
触发者必须设置 <code>aria-haspopup="menu"</code>、<code>aria-expanded</code>、<code>aria-controls</code>；菜单项使用 <code>role="menuitem"</code>。
行为：Esc 关闭并归还焦点；上下方向键在菜单项间移动；点击外部关闭；Tab 关闭。

    <Dropdown align="end" width="w-60">
        <template #trigger="{ toggle, triggerId, menuId, expanded }">
            <button :id="triggerId" type="button" aria-haspopup="menu" :aria-expanded="expanded" :aria-controls="menuId" @click="toggle">
                菜单
            </button>
        </template>
        <template #default="{ close }">
            <Link href="/settings" class="dropdown-item" role="menuitem" @click="close()">设置</Link>
        </template>
    </Dropdown>

### 7.16 Pagination

Props：<code>links</code>（<code>{url,label,active}[]</code>）、<code>ariaLabel</code>（默认“分页”）。
行为：<code>aria-current="page"</code> 标记当前页；无 url 的项渲染为禁用文本；服务端生成的标签通过 <code>v-html</code> 保留实体符号。
规则：分页标签由服务端返回时保持可信；不要从用户输入拼 HTML。移动端允许换行。

### 7.17 Toast

| Prop | 类型 | 默认 | 说明 |
| --- | --- | --- | --- |
| <code>open</code> | boolean | — | v-model:open |
| <code>message</code> | string | — | 文本 |
| <code>variant</code> | info / success / warn / danger | success | 图标/语义 |
| <code>duration</code> | number | 4000 | 毫秒；0 表示不自动关闭 |

事件：<code>update:open</code>、<code>close</code>。
行为：Teleport 到 body，<code>role="status"</code> + <code>aria-live="polite"</code>；不抢焦点；右下角堆叠；移动端左右 12px。动效：进入 160ms、退出 120ms，上移/下移 8px，只动 opacity/transform。
规则：只用于非关键确认；错误信息留在表单内，不要只靠 Toast（<code>quick-reference.md</code> §8 <code>persistent-errors</code>）。

### 7.18 Icon

| Prop | 类型 | 默认 | 说明 |
| --- | --- | --- | --- |
| <code>name</code> | string | — | 图标名（见下） |
| <code>size</code> | number / string | 18 | 像素 |
| <code>label</code> | string | — | 提供则 <code>role="img"</code> + aria-label；否则 aria-hidden |
| <code>strokeWidth</code> | number | 1.75 | 线宽 |

可用图标：menu、x、chevron-up/down/left/right、chevrons-up-down、search、home、book、terminal、trophy、file、users、message、settings、shield、mail、user、logout、moon、sun、plus、check、alert-triangle、info、x-circle、check-circle、inbox、arrow-left/right、external、panel-left/right、more、clock、database、filter、refresh、eye、eye-off、loader、copy、lock、spark。
规则：同一层级只用一种图标风格；装饰图标必须 aria-hidden；图标按钮必须有文字替代。

## 8. 页面模板

所有页面共用 <code>AppLayout</code>：桌面左侧导航 + 顶栏，移动端抽屉。页面内容只负责“标题 + 主内容 + 页面级操作”。

### 8.1 列表页（题目 / 记录 / 用户 / 比赛）

    <PageHeader title="题目" description="按难度、标签和通过率检索题库">
        <template #actions>
            <Button variant="secondary" icon="filter">筛选</Button>
            <Button variant="primary" icon="plus">新建题目</Button>
        </template>
    </PageHeader>

    <form class="mb-4 flex flex-wrap items-end gap-2">
        <Field label="难度"><Select :options="difficulties" /></Field>
        <Field label="关键词"><Input name="key" placeholder="PID / 标题 / 文件名" /></Field>
        <Button type="submit" variant="secondary">检索</Button>
    </form>

    <DataTable :columns="columns" :rows="rows" row-key="id" :sort-key="sortKey" :sort-direction="sortDirection" />
    <Pagination class="mt-4" :links="links" />

规则：

- 筛选区不放进卡片里再加一层边框；筛选条件多时用一行 flex-wrap，最多两行。
- 表格是页面主体，不再套 Card；空状态和加载态由 DataTable 处理。
- 主操作放标题右侧；破坏性操作不放标题右侧。

### 8.2 详情页（题目 / 提交 / 比赛）

    <PageHeader :title="problem.name" :description="problem.filename">
        <template #meta>
            <Badge variant="accent">P{{ problem.id }}</Badge>
            <span class="text-xs text-muted">时间限制 {{ problem.timeLimit }}s</span>
        </template>
        <template #actions>
            <Button variant="primary">提交代码</Button>
        </template>
    </PageHeader>

    <div class="grid gap-6 lg:grid-cols-[minmax(0,1fr)_300px]">
        <Card title="题目描述"><div class="prose-cogs">...</div></Card>
        <aside class="space-y-4">
            <Card title="统计">...</Card>
            <Card title="相关题目">...</Card>
        </aside>
    </div>

规则：正文列 <code>minmax(0,1fr)</code> 防止代码块撑破；侧栏 280–320px；移动端单列，侧栏在正文之后。

### 8.3 表单页（设置 / 新建 / 编辑）

    <PageHeader title="设置" description="修改个人资料与外观" />
    <form class="max-w-2xl space-y-4" @submit.prevent="save">
        <Card title="基本资料">
            <div class="space-y-4">
                <Field label="昵称" :error="errors.name"><Input v-model="form.name" name="name" /></Field>
                <Field label="邮箱" hint="用于头像与通知" :error="errors.email"><Input v-model="form.email" type="email" name="email" /></Field>
                <Field label="个人介绍"><Textarea v-model="form.memo" :rows="5" name="memo" /></Field>
            </div>
            <template #footer>
                <Button variant="secondary" type="button">取消</Button>
                <Button variant="primary" type="submit" :loading="saving">保存</Button>
            </template>
        </Card>
    </form>

规则：单列表单最大 640–720px；标签在字段上方；错误在字段下方并通过 Field 自动关联；提交按钮保持可用直到请求发出（<code>quick-reference.md</code> §8 <code>submit-not-pre-disabled</code>）。

### 8.4 仪表盘（首页 / 后台）

    <PageHeader title="后台管理" description="内容、评测、用户与系统设置" />
    <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
        <Card title="题目">...</Card>
        <Card title="评测">...</Card>
        <Card title="用户">...</Card>
    </div>

规则：卡片同一行等高；每张卡只放一个主题；数字指标用 22–30px 等宽数字 + 12px 标签；不要把所有入口堆成 20 个同权按钮。

### 8.5 认证页（登录 / 注册 / 找回密码）

    <div class="mx-auto w-full max-w-md py-10">
        <Card title="登录" description="使用 COGS 账号继续">
            <form class="space-y-4" method="post" action="/login">
                <Field label="用户名"><Input name="username" autocomplete="username" /></Field>
                <Field label="密码"><Input name="password" type="password" autocomplete="current-password" /></Field>
                <Button type="submit" variant="primary" block>登录</Button>
            </form>
            <template #footer>
                <Link href="/register" class="text-sm text-accent">注册</Link>
                <Link href="/password/forgot" class="text-sm text-accent">忘记密码</Link>
            </template>
        </Card>
    </div>

规则：认证页不显示侧栏分类；表单最大 420px；密码支持 password manager 与粘贴；错误保留输入值。

## 9. Tailwind 与 CSS 类映射

<code>@theme inline</code> 将语义变量暴露为工具类：

| 工具类 | 变量 | 用途 |
| --- | --- | --- |
| <code>bg-canvas</code> | <code>--cogs-bg</code> | 页面底 |
| <code>bg-surface</code> / <code>bg-surface-2</code> / <code>bg-surface-3</code> | <code>--cogs-surface*</code> | 卡片 / 次级 / 选中 |
| <code>text-ink</code> / <code>text-muted</code> / <code>text-faint</code> | <code>--cogs-ink*</code> | 三级文本 |
| <code>border-line</code> / <code>border-line-strong</code> | <code>--cogs-line*</code> | 发丝线 / 控件边 |
| <code>bg-accent</code> / <code>text-accent</code> / <code>border-accent</code> | <code>--cogs-accent</code> | 强调 |
| <code>bg-accent-soft</code> / <code>border-accent-line</code> | <code>--cogs-accent-soft/line</code> | 选中底 / 强调描边 |
| <code>text-on-accent</code> | <code>--cogs-on-accent</code> | 强调底上的字 |
| <code>text-success</code> / <code>-warn</code> / <code>-danger</code> / <code>-info</code> | 状态色 | 语义文字 |
| <code>bg-success-soft</code> 等 | 状态 soft | 语义底 |
| <code>rounded-cogs</code> / <code>rounded-cogs-lg</code> | <code>--cogs-radius</code> | 圆角 |
| <code>shadow-cogs</code> / <code>shadow-cogs-lg</code> | <code>--cogs-shadow</code> | 阴影 |
| <code>font-display</code> | <code>--font-display</code> | 品牌衬线 |
| <code>tnum</code>（自定义类） | — | 等宽数字 |

兼容类（不得删除，现有页面依赖）：

- <code>.cogs-shell</code>：根容器、壁纸层、底色。
- <code>.cogs-nav</code> 与 <code>.cogs-nav.inverse</code>：顶栏与深色导航。
- <code>.cogs-panel</code>：白底面板（现为 surface + 发丝线 + 13px 圆角）。
- <code>.cogs-table</code>：全站数据表；移动端自动横向滚动。
- <code>.prose-cogs</code>：题面/公告排版。
- <code>.doing</code> / <code>.todo</code> / <code>.ok</code> / <code>.no</code>：状态文字色。

## 10. 响应式断点

| 断点 | 行为 |
| --- | --- |
| &lt;640 | 单列；隐藏面包屑，顶栏显示菜单 + 品牌标 + 当前页；页面 gutter 16px；表格横向滚动 |
| 640–767 | 显示面包屑；表单可两列；gutter 24px |
| 768–1023 | 显示顶栏搜索；无侧栏，抽屉导航；页面 gutter 24px；卡片两列 |
| 1024–1279 | 固定左侧栏 248px（可折叠 72px）；内容最大 1320px；gutter 32px |
| ≥1280 | 同上，内容居中；三列卡片可用 |

- 侧栏折叠状态写入 <code>localStorage["cogs.sidebar"]</code>，只影响桌面端；移动端抽屉始终显示完整标签。
- 表格：&lt;768px 时裸 <code>.cogs-table</code> 变为可横向滚动的块级容器；DataTable 由 <code>.data-table-wrap</code> 承担滚动，页面本身不产生横向滚动。
- 动效在移动端不额外加速；不给触屏做 pointer 模拟。
- 任何断点都不得出现横向页面滚动；用 Chrome 390/768/1024/1440 四档检查。

## 11. 可访问性清单

交付前逐项确认：

- [ ] 正文对比度 ≥ 4.5:1；大字 ≥ 3:1；暗色单独检查。
- [ ] 所有 icon-only 按钮有 <code>aria-label</code>；装饰图标 <code>aria-hidden="true"</code>。
- [ ] 所有表单字段有可见 <code>&lt;label for&gt;</code>；错误通过 <code>aria-describedby</code> 关联；错误同时有文字。
- [ ] 标题层级从 h1 逐级向下，不跳级；页面只有一个 h1。
- [ ] 跳转链接是第一个可 Tab 元素，获得焦点时可见。
- [ ] 焦点环 2px、offset 2px，出现即完整，不被 sticky 顶栏遮挡。
- [ ] Tab 顺序与视觉顺序一致；没有 >0 的 tabindex。
- [ ] 对话框打开后焦点移入、Tab 循环、Esc 关闭、关闭后焦点归还触发者。
- [ ] Tabs 支持方向键 / Home / End；Dropdown 支持 Esc / 上下键；菜单按钮报告 <code>aria-expanded</code>。
- [ ] 状态不只靠颜色：通过/失败同时有文字或图标。
- [ ] 表格可排序时 <code>aria-sort</code> 正确；表头 <code>scope="col"</code>；空状态有说明。
- [ ] Toast 使用 <code>aria-live="polite"</code>，不抢焦点；错误不依赖自动消失的 Toast。
- [ ] <code>prefers-reduced-motion</code> 下无位移、无持续动画，内容不隐藏。
- [ ] 触控目标：桌面 24×24 以上；移动端主要控件 36–44px，图标按钮 36px 且间距 ≥8px。
- [ ] 不阻止粘贴、不阻止密码管理器；认证流程可用键盘完成。
- [ ] 页面 <code>lang="zh-CN"</code>；图片有 alt（装饰图为空 alt）。
- [ ] 404/错误页也有明确返回路径，不出现死胡同。

对应 <code>taste-skill/references/gate.md</code> 的 <code>a11y-name</code>、<code>img-alt</code>、<code>field-label</code>、<code>heading-order</code>、<code>tabindex</code>、<code>focus-ring</code>、<code>menu-toggle</code> 检查项。

## 12. 反模式清单

- ❌ emoji 当导航/状态图标；混用线性与填充图标。
- ❌ 在组件里写 <code>#0f6b66</code>、<code>bg-[#...]</code>；主题切换时颜色不跟随。
- ❌ 玻璃拟态、彩色渐变、发光、彩色阴影、内阴影、装饰性 blur。
- ❌ 卡片套卡片、表格套卡片形成双边框。
- ❌ 2012 式粗边框表格、斑马纹 + 全边框 + 居中数字。
- ❌ 滚动入场、视差、自动轮播、无限脉冲、闪烁状态点。
- ❌ hover 才显示关键信息；hover 触发的菜单无法键盘操作。
- ❌ placeholder 当标签；错误只显示在页面顶部；错误自动消失。
- ❌ 用红色表示“随机题目”这类非危险操作；一屏多个主按钮。
- ❌ 颜色作为唯一状态；绿/红配对不配文字或图标。
- ❌ 禁用按钮没有语义（看起来能点但无反应）。
- ❌ 对话框用于主导航；对话框没有标题/关闭按钮。
- ❌ 过小的图标点击区（小于 24px）且没有扩展热区。
- ❌ 中文全大写/加宽字距；正文 11px；长文本超过 72ch。
- ❌ 横向页面滚动；移动端表格把页面撑宽。
- ❌ 在移动端保留桌面 hover 效果或 pointer 模拟。
- ❌ 使用 <code>outline: none</code> 且不提供替代焦点样式。

## 13. 迁移与待页面级适配

### 13.1 已完成的底层能力

- <code>app.css</code> 重写：三层 token、亮/暗主题、蓝色/经典主题只改强调色、基础排版、表单基础样式、兼容类、17 个组件类、暗色旧工具类兜底、统一动效与 reduced-motion。
- <code>AppLayout</code> 重构：桌面侧栏（248/72 可折叠）、移动抽屉、顶栏面包屑/搜索/主题切换/信件/用户菜单、跳转链接、Toast、页脚、按 <code>page.url</code> 的页面过渡；props 与 slot 结构未变，<code>/logout</code> 仍为 POST。
- <code>components/ui/</code>：Button、Card、PageHeader、Field、Input、Select、Textarea、Badge、DataTable、EmptyState、Alert、Dialog、Tabs、Dropdown、Pagination、Toast、Icon。
- <code>Gravatar</code> 仅调整圆角与描边。

### 13.2 仍需页面级适配（按优先级）

1. **列表页**：把裸 <code>&lt;table class="cogs-table"&gt;</code> 换成 <code>DataTable</code>（获得排序、空状态、骨架屏、移动端滚动容器），或至少外包 <code>.data-table-wrap</code>。当前 CSS 已保证移动端不撑破页面，但表头不会吸附。
2. **筛选与操作区**：筛选表单改用 Field/Input/Select；标题右侧操作改用 Button；“随机题目”不要用红色危险样式。
3. **标签墙**：题目分类 76 个 chip 造成首屏过长；改为可折叠的“分类”下拉或最多两行 + “更多”披露。
4. **首页/公告的旧 HTML**：<code>siteHead</code> / <code>indexHtml</code> 内含居中的绿色大标题，阅读节奏与设计系统冲突；建议在 CMS 侧用 <code>.prose-cogs</code> 包裹或清理内联字体/颜色。
5. **认证页**：登录/注册卡片改用 Card + Field + Button；登录失败时保留输入并显示字段级错误。
6. **详情页**：题目/提交/比赛详情用 PageHeader + <code>lg:grid-cols-[minmax(0,1fr)_300px]</code>；代码块统一深色 <code>.prose-cogs pre</code>。
7. **后台首页**：五张 <code>rounded-xl bg-white shadow-sm</code> 卡片改为 Card，统一标题层级与入口描述。
8. **数字列**：通过/提交/用时/内存等列右对齐并使用 <code>tabular-nums</code>；排序链接改为表头 <code>aria-sort</code>。
9. **旧工具类清理**：逐步把 <code>bg-white</code> / <code>rounded-xl</code> / <code>shadow-sm</code> / <code>text-slate-500</code> 替换为语义类；暗色兼容层只是过渡，不应成为长期依赖。
10. **主题设置**：设置页保存的 <code>userStyle</code> 是服务端权威；顶栏切换写入 <code>localStorage["cogs.theme"]</code> 作为本机偏好，服务端值变化时会清除本地覆盖。

### 13.3 验证命令

    cd <repo>
    bun run types:check
    bun run build

视觉检查至少覆盖：1440×900 亮/暗、1024×768、768×1024、390×844；移动抽屉；键盘 Tab 走查；<code>prefers-reduced-motion</code> 模拟。
