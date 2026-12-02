<script setup lang="ts" generic="T extends Record<string, unknown>">
import Icon from './Icon.vue';
import EmptyState from './EmptyState.vue';

type Column = {
    key: string;
    label: string;
    align?: 'left' | 'center' | 'right';
    width?: string;
    sortable?: boolean;
    class?: string;
};

const props = withDefaults(
    defineProps<{
        columns: Column[];
        rows: T[];
        rowKey?: keyof T | ((row: T, index: number) => string | number);
        loading?: boolean;
        emptyTitle?: string;
        emptyDescription?: string;
        caption?: string;
        stickyHeader?: boolean;
        dense?: boolean;
        sortKey?: string;
        sortDirection?: 'asc' | 'desc';
    }>(),
    {
        loading: false,
        emptyTitle: '暂无数据',
        emptyDescription: '',
        stickyHeader: false,
        dense: false,
    },
);

const emit = defineEmits<{ 'sort-change': [payload: { key: string; direction: 'asc' | 'desc' }] }>();

function keyOf(row: T, index: number): string {
    const key = props.rowKey;
    if (typeof key === 'function') return String(key(row, index));
    if (key !== undefined) return String(row[key]);
    return String(index);
}

function format(value: unknown): string {
    if (value === null || value === undefined) return '';
    return String(value);
}

function alignClass(align?: 'left' | 'center' | 'right'): string {
    if (align === 'right') return 'text-right';
    if (align === 'center') return 'text-center';
    return 'text-left';
}

function ariaSort(column: Column): 'ascending' | 'descending' | 'none' | undefined {
    if (!column.sortable) return undefined;
    if (props.sortKey !== column.key) return 'none';
    return props.sortDirection === 'asc' ? 'ascending' : 'descending';
}

function onSort(column: Column) {
    if (!column.sortable) return;
    const next = props.sortKey === column.key && props.sortDirection === 'asc' ? 'desc' : 'asc';
    emit('sort-change', { key: column.key, direction: next });
}
</script>

<template>
    <div class="data-table-wrap" :class="{ 'is-sticky': stickyHeader }">
        <table class="cogs-table data-table" :class="{ 'is-dense': dense }">
            <caption v-if="caption" class="sr-only">
                {{ caption }}
            </caption>
            <thead>
                <tr>
                    <th
                        v-for="column in columns"
                        :key="column.key"
                        scope="col"
                        :class="[alignClass(column.align), column.class]"
                        :style="column.width ? { width: column.width } : undefined"
                        :aria-sort="ariaSort(column)"
                    >
                        <button v-if="column.sortable" type="button" class="table-sort" @click="onSort(column)">
                            <span>{{ column.label }}</span>
                            <Icon
                                :name="
                                    sortKey === column.key
                                        ? sortDirection === 'asc'
                                            ? 'chevron-up'
                                            : 'chevron-down'
                                        : 'chevrons-up-down'
                                "
                                :size="12"
                            />
                        </button>
                        <template v-else>{{ column.label }}</template>
                    </th>
                </tr>
            </thead>
            <tbody v-if="loading">
                <tr v-for="n in 5" :key="n">
                    <td :colspan="columns.length">
                        <div class="skeleton h-4 w-full" />
                    </td>
                </tr>
            </tbody>
            <tbody v-else-if="rows.length">
                <tr v-for="(row, index) in rows" :key="keyOf(row, index)">
                    <td v-for="column in columns" :key="column.key" :class="[alignClass(column.align), column.class]">
                        <slot :name="`cell-${column.key}`" :row="row" :value="row[column.key]" :index="index">
                            {{ format(row[column.key]) }}
                        </slot>
                    </td>
                </tr>
            </tbody>
        </table>
        <div v-if="!loading && !rows.length">
            <EmptyState :title="emptyTitle" :description="emptyDescription" />
        </div>
    </div>
</template>
