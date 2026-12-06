export type ResultTone = 'success' | 'warn' | 'danger' | 'info' | 'neutral';
export type LetterGroup = { letter: string; count: number };

const LETTERS: Record<string, { label: string; tone: ResultTone; title: string }> = {
    A: { label: 'AC', tone: 'success', title: '通过' },
    W: { label: 'WA', tone: 'danger', title: '答案错误' },
    T: { label: 'TLE', tone: 'warn', title: '超出时间限制' },
    M: { label: 'MLE', tone: 'warn', title: '超出内存限制' },
    E: { label: 'RE', tone: 'danger', title: '运行错误' },
    R: { label: 'R', tone: 'danger', title: '缺少输出文件' },
    C: { label: 'CE', tone: 'danger', title: '编译错误' },
    D: { label: 'D', tone: 'warn', title: '缺少测试数据或答案' },
    N: { label: 'N', tone: 'neutral', title: '没有源码' },
    P: { label: 'P', tone: 'info', title: '部分得分' },
};

export function resultLetters(result?: string | null): string[] {
    const lines = (result ?? '').split('\n');
    const letters: string[] = [];
    for (const line of lines) {
        const trimmed = line.trim();
        if (!trimmed) break;
        if (!/^[AWTMERCDNP]+$/i.test(trimmed)) break;
        letters.push(...trimmed.toUpperCase().split(''));
    }
    return letters;
}

/** 协议字母块可能每 20 个测试点折行，所以连续读取「只含字母」的行（前置空行跳过，遇到空行结束）。 */
export function protocolLetters(value?: string | null): string[] {
    const letters: string[] = [];
    for (const line of (value ?? '').split('\n')) {
        const trimmed = line.trim();
        if (!trimmed) {
            if (letters.length) break;
            continue;
        }
        if (!/^[AWTMERCDNP]+$/i.test(trimmed)) break;
        letters.push(...resultLetters(trimmed));
    }
    return letters;
}

/** 把协议字母按出现顺序聚合成「字母 + 次数」，用于渲染结果徽章。 */
export function letterGroups(value?: string | null): LetterGroup[] {
    const counts = new Map<string, number>();
    for (const letter of protocolLetters(value)) counts.set(letter, (counts.get(letter) ?? 0) + 1);
    return Array.from(counts, ([letter, count]) => ({ letter, count }));
}

export function letterMeta(letter: string) {
    return LETTERS[letter.toUpperCase()] ?? { label: letter, tone: 'neutral' as ResultTone, title: '未知结果' };
}

export function resultSummary(result?: string | null): string {
    if (!result) return 'Pending';
    const first = result.split('\n')[0] ?? '';
    if (/^[AWTMERCDNP]+$/i.test(first.trim())) {
        const letters = resultLetters(result);
        const accepted = letters.filter((letter) => letter === 'A').length;
        return accepted === letters.length && letters.length > 0
            ? `Accepted ${accepted}/${letters.length}`
            : `${accepted}/${letters.length} passed`;
    }
    return first.slice(0, 60);
}

export function isAccepted(result?: string | null, accepted?: number | null): boolean {
    if (typeof accepted === 'number') return accepted === 1;
    const letters = resultLetters(result);
    return letters.length > 0 && letters.every((letter) => letter === 'A');
}
