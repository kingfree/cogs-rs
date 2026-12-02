<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { computed } from 'vue';

type PaginationLink = { url: string | null; label: string; active: boolean };
type LinkKind = 'page' | 'prev' | 'next' | 'other';

type ParsedLink = {
    kind: LinkKind;
    label: string;
    page: number | null;
    url: string | null;
    active: boolean;
};

type PaginationItem = {
    key: string;
    page: number | null;
    url: string | null;
    active: boolean;
};

const props = withDefaults(
    defineProps<{
        links: PaginationLink[];
        ariaLabel?: string;
    }>(),
    { ariaLabel: '分页' },
);

const namedEntities: Record<string, string> = {
    amp: '&',
    apos: "'",
    hellip: '…',
    laquo: '«',
    lsaquo: '‹',
    lt: '<',
    gt: '>',
    mdash: '—',
    nbsp: ' ',
    ndash: '–',
    quot: '"',
    raquo: '»',
    rsaquo: '›',
};

function decodeEntities(value: string): string {
    return value.replace(/&(#x?[0-9a-f]+|[a-z][a-z0-9]+);/gi, (entity, code: string) => {
        if (code.startsWith('#')) {
            const hex = code.charAt(1).toLowerCase() === 'x';
            const point = Number.parseInt(code.slice(hex ? 2 : 1), hex ? 16 : 10);
            if (!Number.isFinite(point)) return entity;
            try {
                return String.fromCodePoint(point);
            } catch {
                return entity;
            }
        }
        return namedEntities[code.toLowerCase()] ?? entity;
    });
}

function plainLabel(label: string): string {
    return decodeEntities(label.replace(/<[^>]*>/g, ' '))
        .replace(/\s+/g, ' ')
        .trim();
}

const parsedLinks = computed<ParsedLink[]>(() =>
    props.links.map((link) => {
        const label = plainLabel(link.label);
        const lower = label.toLowerCase();
        const numeric = /^\d+$/.test(label) ? Number(label) : null;
        let kind: LinkKind = 'other';
        if (
            lower.includes('previous') ||
            lower.includes('prev') ||
            lower === '上一页' ||
            label.startsWith('«') ||
            label.startsWith('‹')
        ) {
            kind = 'prev';
        } else if (
            lower.includes('next') ||
            lower === '下一页' ||
            label.endsWith('»') ||
            label.endsWith('›')
        ) {
            kind = 'next';
        } else if (numeric !== null) {
            kind = 'page';
        }
        return {
            kind,
            label,
            page: kind === 'page' ? numeric : null,
            url: link.url,
            active: link.active,
        };
    }),
);

const pageLinks = computed(() => {
    const map = new Map<number, { url: string | null; active: boolean }>();
    for (const link of parsedLinks.value) {
        if (link.kind !== 'page' || link.page === null) continue;
        map.set(link.page, { url: link.url, active: link.active });
    }
    return map;
});

const lastPage = computed(() => {
    let last = 0;
    for (const page of pageLinks.value.keys()) last = Math.max(last, page);
    return last;
});

const currentPage = computed(() => {
    for (const link of parsedLinks.value) {
        if (link.kind === 'page' && link.active && link.page !== null) return link.page;
    }
    return 1;
});

const previousUrl = computed(() => parsedLinks.value.find((link) => link.kind === 'prev')?.url ?? null);
const nextUrl = computed(() => parsedLinks.value.find((link) => link.kind === 'next')?.url ?? null);

const items = computed<PaginationItem[]>(() => {
    const total = lastPage.value;
    if (total < 2) return [];

    const current = Math.min(Math.max(currentPage.value, 1), total);
    const wanted = new Set<number>([1, total]);
    for (let page = current - 2; page <= current + 2; page += 1) {
        if (page >= 1 && page <= total) wanted.add(page);
    }

    const pages = Array.from(wanted).sort((a, b) => a - b);

    const list: PaginationItem[] = [];
    for (const page of pages) {
        const previous = list[list.length - 1];
        if (previous && previous.page !== null && page - previous.page > 1) {
            list.push({ key: `ellipsis-${page}`, page: null, url: null, active: false });
        }
        list.push({
            key: `page-${page}`,
            page,
            url: pageLinks.value.get(page)?.url ?? null,
            active: page === current,
        });
    }
    return list;
});

const hasPages = computed(() => lastPage.value > 1);
</script>

<template>
    <nav v-if="hasPages" :aria-label="ariaLabel" class="pagination flex-wrap">
        <Link v-if="previousUrl" :href="previousUrl" class="page-link bg-surface hover:bg-surface-2" aria-label="上一页">
            上一页
        </Link>
        <span v-else class="page-link bg-surface is-disabled" aria-disabled="true">上一页</span>

        <template v-for="item in items" :key="item.key">
            <span v-if="item.page === null" class="page-link bg-surface is-disabled" aria-hidden="true">…</span>
            <span
                v-else-if="item.active"
                class="page-link is-active"
                aria-current="page"
                :aria-label="`第 ${item.page} 页`"
            >
                {{ item.page }}
            </span>
            <Link
                v-else-if="item.url"
                :href="item.url"
                class="page-link bg-surface hover:bg-surface-2"
                :aria-label="`第 ${item.page} 页`"
            >
                {{ item.page }}
            </Link>
            <span v-else class="page-link bg-surface is-disabled" aria-disabled="true" :aria-label="`第 ${item.page} 页`">
                {{ item.page }}
            </span>
        </template>

        <Link v-if="nextUrl" :href="nextUrl" class="page-link bg-surface hover:bg-surface-2" aria-label="下一页">
            下一页
        </Link>
        <span v-else class="page-link bg-surface is-disabled" aria-disabled="true">下一页</span>
    </nav>
</template>
