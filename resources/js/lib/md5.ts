const SHIFTS = [7, 12, 17, 22, 5, 9, 14, 20, 4, 11, 16, 23, 6, 10, 15, 21];
/** MD5 的 64 个加法常量：floor(|sin(i + 1)| · 2^32)，按 32 位有符号整数参与运算。 */
const CONSTANTS = Array.from({ length: 64 }, (_, i) => Math.floor(Math.abs(Math.sin(i + 1)) * 2 ** 32) | 0);

export function md5(input: string): string {
    return hex(md51(unescape(encodeURIComponent(input))));
}

function md51(s: string): number[] {
    const n = s.length;
    const state = [1732584193, -271733879, -1732584194, 271733878];
    let i = 64;
    for (; i <= n; i += 64) md5cycle(state, md5blk(s.substring(i - 64, i)));
    const tail = Array.from({ length: 16 }, () => 0);
    const rest = s.substring(i - 64);
    for (let j = 0; j < rest.length; j++) tail[j >> 2] |= rest.charCodeAt(j) << ((j % 4) * 8);
    tail[rest.length >> 2] |= 0x80 << ((rest.length % 4) * 8);
    if (rest.length > 55) {
        md5cycle(state, tail);
        tail.fill(0);
    }
    tail[14] = n * 8;
    md5cycle(state, tail);
    return state;
}

function md5blk(s: string): number[] {
    const blocks = Array.from({ length: 16 }, () => 0);
    for (let i = 0; i < 64; i += 4) {
        blocks[i >> 2] =
            s.charCodeAt(i) + (s.charCodeAt(i + 1) << 8) + (s.charCodeAt(i + 2) << 16) + (s.charCodeAt(i + 3) << 24);
    }
    return blocks;
}

/** 第 i 步的混合：四个分组各用不同的布尔函数，消息字下标按 5i+1 / 3i+5 / 7i 轮转。 */
function mix(i: number, a: number, b: number, c: number, d: number, x: number): number {
    const f = i < 16 ? (b & c) | (~b & d) : i < 32 ? (b & d) | (c & ~d) : i < 48 ? b ^ c ^ d : c ^ (b | ~d);
    const sum = (a + f + x + CONSTANTS[i]) | 0;
    const shift = SHIFTS[(i >> 4) * 4 + (i % 4)];
    return (b + ((sum << shift) | (sum >>> (32 - shift)))) | 0;
}

function md5cycle(x: number[], k: number[]) {
    const v = [x[0], x[1], x[2], x[3]];
    for (let i = 0; i < 64; i++) {
        const at = (4 - (i % 4)) % 4;
        const word = i < 16 ? i : i < 32 ? (5 * i + 1) % 16 : i < 48 ? (3 * i + 5) % 16 : (7 * i) % 16;
        v[at] = mix(i, v[at], v[(at + 1) % 4], v[(at + 2) % 4], v[(at + 3) % 4], k[word]);
    }
    for (let j = 0; j < 4; j++) x[j] = (v[j] + x[j]) | 0;
}

/** 摘要按小端序写出每个 32 位字（MD5 规范要求）。 */
function hex(words: number[]) {
    return words
        .map((v) => [0, 8, 16, 24].map((s) => ((v >>> s) & 0xff).toString(16).padStart(2, '0')).join(''))
        .join('');
}
