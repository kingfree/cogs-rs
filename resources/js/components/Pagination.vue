<script setup lang="ts">
import { Link } from '@inertiajs/vue3';

defineProps<{
    links: { url: string | null; label: string; active: boolean }[];
}>();
</script>

<template>
    <nav class="mt-4 flex flex-wrap gap-2 text-sm">
        <template v-for="(link, index) in links" :key="index">
            <Link
                v-if="link.url"
                :href="link.url"
                class="rounded border px-2 py-1"
                :class="link.active ? 'border-teal-700 bg-teal-700 text-white' : 'border-slate-300'"
                v-html="link.label"
            />
            <span v-else class="rounded border border-transparent px-2 py-1 text-slate-400" v-html="link.label" />
        </template>
    </nav>
</template>
