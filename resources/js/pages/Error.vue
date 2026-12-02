<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import AppLayout from '../layouts/AppLayout.vue';
import Button from '../components/ui/Button.vue';
import Card from '../components/ui/Card.vue';
import PageHeader from '../components/ui/PageHeader.vue';

defineProps<{ error: { status: number; message: string } }>();

function goBack() {
    if (typeof window !== 'undefined' && window.history.length > 1) {
        window.history.back();
    }
}
</script>

<template>
    <AppLayout>
        <div class="mx-auto w-full max-w-xl py-8">
            <PageHeader eyebrow="Error" :title="`错误 ${error.status}`" :description="error.message" />
            <Card>
                <p class="text-sm text-muted">可以尝试：</p>
                <ul class="mt-2 list-disc space-y-1 pl-5 text-sm text-muted">
                    <li>检查地址是否输入正确；</li>
                    <li>确认页面没有被移动或删除；</li>
                    <li>如果这是权限页面，请先登录或联系管理员。</li>
                </ul>
                <template #footer>
                    <Link href="/" class="btn btn-primary">返回首页</Link>
                    <Button variant="secondary" icon="arrow-left" @click="goBack">返回上一页</Button>
                </template>
            </Card>
        </div>
    </AppLayout>
</template>
