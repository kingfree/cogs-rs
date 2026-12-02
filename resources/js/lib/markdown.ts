import DOMPurify from 'dompurify';
import MarkdownIt from 'markdown-it';

/**
 * Markdown 渲染与历史 HTML 净化的统一入口。
 * 所有函数都返回已经过 DOMPurify 净化的字符串，可直接用于 v-html。
 */
const markdown = new MarkdownIt({
    html: false,
    linkify: true,
    breaks: true,
});

const SANITIZE_CONFIG = {
    USE_PROFILES: { html: true },
} as const;

/** 代码块 / 行内代码，用于避免把示例代码里的标签误判为历史 HTML。 */
const CODE_SEGMENT = /```[\s\S]*?```|~~~[\s\S]*?~~~|`[^`\n]*`/g;

/**
 * 只认常见富文本标签，且标签名后必须是空白、`/` 或 `>`，
 * 避免把 `<https://example.com>`、`<p@example.com>` 这类 Markdown 自动链接当成 HTML。
 */
const HTML_TAG =
    /<\/?(?:a|abbr|article|aside|b|blockquote|br|code|dd|del|details|div|dl|dt|em|figcaption|figure|h[1-6]|hr|i|img|kbd|li|mark|ol|p|pre|s|section|small|span|strong|sub|sup|summary|table|tbody|td|th|thead|tr|u|ul)(?:\s[^<>]*?)?\s*\/?>/i;

const HTML_COMMENT_OR_DOCTYPE = /<!--|<!doctype\s/i;

function normalize(source?: string | null): string {
    return typeof source === 'string' ? source : '';
}

/** Markdown 源码 -> 净化后的 HTML。 */
export function renderMarkdown(source?: string | null): string {
    return DOMPurify.sanitize(markdown.render(normalize(source)), SANITIZE_CONFIG);
}

/** 把旧站绝对路径改写到重构版路由，避免历史正文里的图片和链接 404。 */
function normalizeLegacyUrls(html: string): string {
    return html
        .replace(/\/cogs\/images\//g, '/images/')
        .replace(/\/cogs\/style\/cogs\.png/g, '/cogs.png')
        .replace(/\/cogs\/index\.php/g, '/')
        .replace(/\/cogs\/problem\/problem\.php\?pid=(\d+)/g, '/problems/$1')
        .replace(/\/cogs\/page\/page\.php\?aid=(\d+)/g, '/pages/$1')
        .replace(/\/cogs\/user\/detail\.php\?uid=(\d+)/g, '/users/$1')
        .replace(/\/cogs\/submit\/code\.php\?id=(\d+)/g, '/submissions/$1')
        .replace(/\/cogs\/contest\/problem\.php\?ctid=(\d+)/g, '/contests/$1');
}

/** 历史富文本 HTML -> 净化后的 HTML。 */
export function renderLegacyHtml(html?: string | null): string {
    return DOMPurify.sanitize(normalizeLegacyUrls(normalize(html)), SANITIZE_CONFIG);
}

/** 粗略判断一段内容是否来自历史 HTML 富文本（而不是 Markdown）。 */
export function looksLikeHtml(source?: string | null): boolean {
    const text = normalize(source).trim();
    if (!text) return false;

    const withoutCode = text.replace(CODE_SEGMENT, '');
    return HTML_COMMENT_OR_DOCTYPE.test(withoutCode) || HTML_TAG.test(withoutCode);
}
