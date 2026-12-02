<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import AppLayout from '../../layouts/AppLayout.vue';
import Card from '../../components/ui/Card.vue';
import MarkdownView from '../../components/MarkdownView.vue';
import PageHeader from '../../components/ui/PageHeader.vue';

defineProps<{ title: string; body: string }>();
</script>

<template>
    <AppLayout>
        <div class="mx-auto w-full max-w-3xl">
            <PageHeader title="帮助" :description="title" eyebrow="帮助中心" />
            <Card>
                <MarkdownView :source="body" />
            </Card>
            <p class="mt-6 text-sm">
                <Link href="/" class="text-accent hover:underline">返回首页</Link>
            </p>
        </div>
    </AppLayout>
</template>
