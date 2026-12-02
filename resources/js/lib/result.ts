export type ResultTone = 'success' | 'warn' | 'danger' | 'info' | 'neutral';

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
