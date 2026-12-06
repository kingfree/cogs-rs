/** 用户的展示名：昵称优先，其次用户名；两者都没有时用调用方给的兜底文案。 */
export function userLabel(user?: { name: string; username: string } | null, fallback = '已注销用户'): string {
    return user?.name || user?.username || fallback;
}

/** Unix 秒 → 本地时间字符串；给出 options 时按 zh-CN 格式化，否则用浏览器默认格式。 */
export function formatTime(ts: number, options?: Intl.DateTimeFormatOptions): string {
    const date = new Date(ts * 1000);
    return options ? date.toLocaleString('zh-CN', options) : date.toLocaleString();
}

/** 按关键词过滤列表：任一字段的小写文本命中即保留；关键词为空时原样返回。 */
export function filterRows<T>(
    rows: T[],
    keyword: string,
    fields: (row: T) => (string | number | null | undefined)[],
): T[] {
    const query = keyword.trim().toLowerCase();
    if (!query) return rows;
    return rows.filter((row) =>
        fields(row).some((field) =>
            String(field ?? '')
                .toLowerCase()
                .includes(query),
        ),
    );
}
