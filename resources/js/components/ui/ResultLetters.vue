<script setup lang="ts">
import { computed } from 'vue';
import { letterGroups, letterMeta } from '../../lib/result';
import Badge from './Badge.vue';

const props = defineProps<{ result?: string | null; size?: 'sm' | 'md' }>();
const groups = computed(() => letterGroups(props.result));
</script>

<template>
    <div v-if="groups.length" class="flex flex-wrap items-center">
        <Badge
            v-for="group in groups"
            :key="group.letter"
            :variant="letterMeta(group.letter).tone"
            :size="size"
            :title="letterMeta(group.letter).title"
        >
            {{ letterMeta(group.letter).label }}{{ group.count > 1 ? ` ×${group.count}` : '' }}
        </Badge>
    </div>
</template>
