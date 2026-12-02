<script setup lang="ts">
import { computed } from 'vue';
import { md5 } from '../lib/md5';

const props = defineProps<{
    email?: string | null;
    size?: number;
}>();

const src = computed(() => {
    const email = (props.email ?? '').trim().toLowerCase();
    const size = props.size ?? 28;
    const hash = email ? md5(email) : 'd41d8cd98f00b204e9800998ecf8427e';
    return `https://cravatar.cn/avatar/${hash}?s=${size}&d=identicon`;
});
</script>

<template>
    <img
        :src="src"
        :width="size ?? 28"
        :height="size ?? 28"
        class="inline-block rounded-full bg-surface-2 object-cover align-middle ring-1 ring-line"
        alt=""
    />
</template>
