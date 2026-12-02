/**
 * 页面繁简转换：OpenCC 转换器 + DOM 应用器。
 *
 * 设计要点：
 * - 每个文本节点 / 属性值都用 WeakMap 记住「原文」，切换语言时永远从原文重新转换，
 *   避免「简 → 繁 → 简」的二次漂移（OpenCC 的短语表并不是幂等的）。
 * - 文本节点可能被 Vue 重新渲染（Inertia 换页 / 列表刷新），所以用「当前值是否等于上次输出」
 *   判断是否出现了新的原文；是则把当前值当作新的原文。
 * - 代码块、编辑器、输入控件与可编辑区域永不转换，避免破坏源码和用户正在输入的内容。
 */

export type Locale = 'zh-CN' | 'zh-TW';

export const DEFAULT_LOCALE: Locale = 'zh-CN';
export const LOCALE_STORAGE_KEY = 'cogs.locale';
export const LOCALE_COOKIE_NAME = 'cogs_locale';

/** 语言记忆的有效期：一年。 */
const LOCALE_MAX_AGE = 60 * 60 * 24 * 365;

/** 这些元素内部是「源码 / 用户输入」而不是自然语言，永不转换。 */
const SKIP_TAGS = new Set(['SCRIPT', 'STYLE', 'CODE', 'PRE', 'TEXTAREA', 'INPUT', 'SELECT', 'OPTION']);
/** 显式退出转换的子树（[data-no-i18n]），以及所有可编辑区域（CodeMirror 运行时会挂 contenteditable）。 */
const SKIP_SELECTOR = '[data-no-i18n], [contenteditable]:not([contenteditable="false"])';
const NO_I18N_SELECTOR = '[data-no-i18n]';
/** 需要跟随语言一起转换的属性。 */
const LOCALIZED_ATTRIBUTES = ['placeholder', 'title', 'aria-label'] as const;

type Converter = (text: string) => string;
/** 原文 + 上次转换结果，用于识别「节点是否被重新渲染」。 */
type Original = { source: string; output: string };

const textOriginals = new WeakMap<Text, Original>();
const attributeOriginals = new WeakMap<Element, Map<string, Original>>();

let toTraditional: Converter | null = null;
let toSimplified: Converter | null = null;
let loadingTraditional: Promise<void> | null = null;
let loadingSimplified: Promise<void> | null = null;

/**
 * OpenCC 的词典很大，只有用户真的切到繁体时才按需加载对应方向，
 * 首屏与简体用户不需要为它付出 bundle 成本。
 */
export async function ensureConverter(locale: Locale): Promise<boolean> {
    if (locale === 'zh-TW') {
        if (toTraditional) return true;
        loadingTraditional ??= import('opencc-js/cn2t')
            .then((module) => {
                toTraditional = module.Converter({ from: 'cn', to: 'tw' });
            })
            .catch(() => {
                loadingTraditional = null;
            });
        await loadingTraditional;
        return Boolean(toTraditional);
    }

    if (toSimplified) return true;
    loadingSimplified ??= import('opencc-js/t2cn')
        .then((module) => {
            toSimplified = module.Converter({ from: 'tw', to: 'cn' });
        })
        .catch(() => {
            loadingSimplified = null;
        });
    await loadingSimplified;
    return Boolean(toSimplified);
}

/** 按目标语言取已加载的转换器；未加载时返回 null（调用方负责 prepare）。 */
function converterFor(locale: Locale): Converter | null {
    return locale === 'zh-TW' ? toTraditional : toSimplified;
}

/** 把任意来源（localStorage / cookie / 属性）的值收敛成受支持的 Locale。 */
export function normalizeLocale(value: unknown): Locale | null {
    if (typeof value !== 'string') return null;

    const raw = value.trim().toLowerCase().replace(/_/g, '-');
    if (!raw) return null;
    if (raw === 'zh-tw' || raw === 'zh-hant' || raw === 'zh-hk' || raw === 'zh-mo' || raw === 'tw' || raw === 'hant') {
        return 'zh-TW';
    }
    if (raw === 'zh-cn' || raw === 'zh-hans' || raw === 'zh-sg' || raw === 'zh' || raw === 'cn' || raw === 'hans') {
        return 'zh-CN';
    }
    return null;
}

/** 简体 ↔ 繁体转换；空串原样返回。 */
export function convertText(text: string, locale: Locale = DEFAULT_LOCALE): string {
    if (!text) return text;

    const target = normalizeLocale(locale) ?? DEFAULT_LOCALE;
    const converter = converterFor(target);
    if (!converter) return text;
    try {
        return converter(text);
    } catch {
        // 转换失败时保留原文，绝不因为语言切换把页面搞空。
        return text;
    }
}

function readCookie(name: string): string | null {
    if (typeof document === 'undefined' || !document.cookie) return null;

    for (const entry of document.cookie.split(';')) {
        const index = entry.indexOf('=');
        if (index === -1) continue;
        if (entry.slice(0, index).trim() !== name) continue;

        const value = entry.slice(index + 1).trim();
        try {
            return decodeURIComponent(value);
        } catch {
            return value;
        }
    }
    return null;
}

function syncHtmlLang(locale: Locale): void {
    if (typeof document === 'undefined') return;
    document.documentElement.lang = locale;
}

/** 读取记忆的语言（localStorage → cookie → 默认简体），并同步 <html lang>。 */
export function readLocale(): Locale {
    if (typeof window === 'undefined') return DEFAULT_LOCALE;

    let stored: Locale | null = null;
    try {
        stored = normalizeLocale(localStorage.getItem(LOCALE_STORAGE_KEY));
    } catch {
        // 隐私模式 / 存储被禁用：退回 cookie。
        stored = null;
    }

    const locale = stored ?? normalizeLocale(readCookie(LOCALE_COOKIE_NAME)) ?? DEFAULT_LOCALE;
    syncHtmlLang(locale);
    return locale;
}

/** 记住语言（localStorage + cookie + <html lang>），写入时机由调用方决定。 */
export function writeLocale(locale: Locale): Locale {
    const target = normalizeLocale(locale) ?? DEFAULT_LOCALE;
    syncHtmlLang(target);

    if (typeof window !== 'undefined') {
        try {
            localStorage.setItem(LOCALE_STORAGE_KEY, target);
        } catch {
            // 存储不可用时只依赖 cookie。
        }

        const secure = window.location.protocol === 'https:' ? '; Secure' : '';
        document.cookie = `${LOCALE_COOKIE_NAME}=${target}; path=/; SameSite=Lax; max-age=${LOCALE_MAX_AGE}${secure}`;
    }
    return target;
}

function isSkipped(element: Element | null): boolean {
    if (!element) return true;
    if (SKIP_TAGS.has(element.tagName)) return true;
    if (element.closest(SKIP_SELECTOR)) return true;
    // 不依赖全局 HTMLElement：非 HTMLElement（如 SVG）上取到 undefined，自然为 false。
    return (element as HTMLElement).isContentEditable === true;
}

/** 属性当前值是否正好是上一次转换的输出（即这次 DOM 变更由转换自身产生）。 */
export function isConvertedAttribute(element: Element | null | undefined, name: string): boolean {
    if (!element) return false;

    const original = attributeOriginals.get(element)?.get(name);
    return Boolean(original && original.output === element.getAttribute(name));
}

/** 文本节点的当前值是否正好是上一次转换的输出（即这次 DOM 变更由转换自身产生）。 */
export function isConvertedTextNode(node: Node | null | undefined): boolean {
    if (!node || node.nodeType !== Node.TEXT_NODE) return false;

    const text = node as Text;
    const original = textOriginals.get(text);
    return Boolean(original && original.output === text.data);
}

/**
 * 节点是否位于「不参与转换」的区域。
 * 供 MutationObserver 回调先过滤掉编辑器内部的变更，避免每敲一个键就全量重跑一遍。
 */
export function isSkippedForLocale(node: Node | null | undefined): boolean {
    if (!node) return true;
    if (node.nodeType === Node.DOCUMENT_FRAGMENT_NODE) return false;

    const element = node.nodeType === Node.ELEMENT_NODE ? (node as Element) : node.parentElement;
    return isSkipped(element);
}

function convertTextNode(node: Text, convert: Converter): void {
    const current = node.data;
    if (!current.trim()) return;

    const original = textOriginals.get(node);
    // 当前值仍是上次的输出 => 沿用记录的原文；否则说明节点被重新渲染，当前值就是新原文。
    const source = original && current === original.output ? original.source : current;
    const output = convert(source);

    if (output !== current) node.data = output;
    // 即使没有变化也保留记录：下次切换时才知道「当前值就是我上次的输出」。
    textOriginals.set(node, { source, output });
}

function convertAttribute(element: Element, name: string, convert: Converter): void {
    if (element.closest(NO_I18N_SELECTOR)) return;

    const current = element.getAttribute(name);
    if (!current || !current.trim()) return;

    const originals = attributeOriginals.get(element) ?? new Map<string, Original>();
    const original = originals.get(name);
    const source = original && current === original.output ? original.source : current;
    const output = convert(source);

    if (output !== current) element.setAttribute(name, output);
    originals.set(name, { source, output });
    attributeOriginals.set(element, originals);
}

/**
 * 把 locale 应用到 root 子树：转换文本节点与 placeholder / title / aria-label。
 * 幂等：对同一份 DOM 反复调用不会产生新的变化，因此可以放心地和 MutationObserver 一起用。
 */
export function applyLocaleToDom(root: ParentNode | null | undefined, locale: Locale = DEFAULT_LOCALE): void {
    if (!root) return;

    const target = normalizeLocale(locale) ?? DEFAULT_LOCALE;
    const convert: Converter = (value) => convertText(value, target);
    const documentNode = root.nodeType === Node.DOCUMENT_NODE ? (root as Document) : (root as Element).ownerDocument;
    if (!documentNode) return;

    const walker = documentNode.createTreeWalker(root as Node, NodeFilter.SHOW_TEXT);
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
        const text = node as Text;
        if (isSkipped(text.parentElement)) continue;
        convertTextNode(text, convert);
    }

    // 根节点自身也要处理（尤其是 applyLocaleToDom(button, locale) 这种窄范围调用）。
    if (root.nodeType === Node.ELEMENT_NODE) {
        const element = root as Element;
        for (const name of LOCALIZED_ATTRIBUTES) convertAttribute(element, name, convert);
    }

    if (!('querySelectorAll' in root)) return;

    const selector = LOCALIZED_ATTRIBUTES.map((name) => `[${name}]`).join(',');
    for (const candidate of root.querySelectorAll(selector)) {
        for (const name of LOCALIZED_ATTRIBUTES) convertAttribute(candidate, name, convert);
    }
}
