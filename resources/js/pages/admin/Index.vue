<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import AppLayout from '../../layouts/AppLayout.vue';
import Badge from '../../components/ui/Badge.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import Icon from '../../components/ui/Icon.vue';
import PageHeader from '../../components/ui/PageHeader.vue';

type AdminLink = { label: string; href: string; hint?: string };
type AdminGroup = { title: string; icon: string; description: string; links: AdminLink[] };

const groups: AdminGroup[] = [
    {
        title: '题目',
        icon: 'book',
        description: '题库内容、标签与导入',
        links: [
            { label: '题目列表', href: '/problems' },
            { label: '添加新题目', href: '/problems/create' },
            { label: '导入 XML', href: '/problems/import' },
        ],
    },
    {
        title: '比赛',
        icon: 'trophy',
        description: '系列、场次与成绩导出',
        links: [
            { label: '比赛列表', href: '/contests' },
            { label: '添加比赛系列', href: '/contests/series/create' },
            { label: '添加比赛场次', href: '/contests/rounds/create' },
            { label: '最近竞赛', href: '/contests/recent' },
        ],
    },
    {
        title: '评测',
        icon: 'terminal',
        description: '评测机与评测记录',
        links: [
            { label: '评测机列表', href: '/admin/graders', hint: '启动 / 停止 / 心跳' },
            { label: '评测记录', href: '/submissions' },
        ],
    },
    {
        title: '用户',
        icon: 'users',
        description: '账号、权限与登录安全',
        links: [
            { label: '用户列表', href: '/users' },
            { label: '权限管理', href: '/admin/privileges' },
            { label: '登录记录', href: '/admin/login-logs' },
        ],
    },
    {
        title: '分组',
        icon: 'lock',
        description: '用户组层级与成员分配',
        links: [{ label: '用户组', href: '/admin/groups', hint: '含层级与成员分配' }],
    },
    {
        title: '分类',
        icon: 'filter',
        description: '题目标签分类维护',
        links: [{ label: '题目标签', href: '/admin/categories' }],
    },
    {
        title: '评论',
        icon: 'message',
        description: '题目与页面下的讨论',
        links: [{ label: '评论列表', href: '/comments' }],
    },
    {
        title: '页面',
        icon: 'file',
        description: '站内静态页面',
        links: [{ label: '页面列表', href: '/pages' }],
    },
];
</script>

<template>
    <AppLayout>
        <PageHeader
            title="后台管理"
            eyebrow="Admin"
            description="内容、评测、用户与系统设置。入口按权限位放开，没有对应权限的页面会返回 403。"
        >
            <template #meta>
                <div class="mt-2 flex flex-wrap items-center gap-2">
                    <Badge variant="neutral">9 个分组</Badge>
                    <Badge variant="outline">操作即时生效</Badge>
                </div>
            </template>
            <template #actions>
                <Link href="/" class="btn btn-ghost">返回站点首页</Link>
            </template>
        </PageHeader>

        <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
            <Card v-for="group in groups" :key="group.title" padding="none">
                <template #header>
                    <h2 class="card-title flex items-center gap-2">
                        <span class="text-faint"><Icon :name="group.icon" :size="15" /></span>
                        {{ group.title }}
                    </h2>
                    <p class="card-desc">{{ group.description }}</p>
                </template>
                <ul class="divide-y divide-line">
                    <li v-for="link in group.links" :key="link.label + link.href">
                        <Link
                            :href="link.href"
                            class="flex items-center justify-between gap-3 px-4 py-2.5 text-sm text-ink transition-colors hover:bg-surface-2"
                        >
                            <span class="min-w-0">
                                <span class="block truncate">{{ link.label }}</span>
                                <span v-if="link.hint" class="block text-xs text-faint">{{ link.hint }}</span>
                            </span>
                            <Icon name="chevron-right" :size="14" class="flex-none text-faint" />
                        </Link>
                    </li>
                </ul>
            </Card>

            <Card padding="none">
                <template #header>
                    <h2 class="card-title flex items-center gap-2">
                        <span class="text-faint"><Icon name="settings" :size="15" /></span>
                        系统
                    </h2>
                    <p class="card-desc">参数、备份与维护操作</p>
                </template>
                <ul class="divide-y divide-line">
                    <li>
                        <Link
                            href="/admin/settings"
                            class="flex items-center justify-between gap-3 px-4 py-2.5 text-sm text-ink transition-colors hover:bg-surface-2"
                        >
                            <span>参数设置</span>
                            <Icon name="chevron-right" :size="14" class="flex-none text-faint" />
                        </Link>
                    </li>
                    <li>
                        <a
                            href="/admin/backup"
                            class="flex items-center justify-between gap-3 px-4 py-2.5 text-sm text-ink transition-colors hover:bg-surface-2"
                        >
                            <span class="min-w-0">
                                <span class="block">下载数据库备份</span>
                                <span class="block text-xs text-faint">database.sqlite，需要参数设置权限</span>
                            </span>
                            <Icon name="database" :size="14" class="flex-none text-faint" />
                        </a>
                    </li>
                    <li>
                        <Link
                            href="/admin/clear-records"
                            class="flex items-center justify-between gap-3 px-4 py-2.5 text-sm text-ink transition-colors hover:bg-surface-2"
                        >
                            <span class="min-w-0">
                                <span class="block">清理孤儿源码</span>
                                <span class="block text-xs text-faint">只删没有提交记录的源码文件</span>
                            </span>
                            <Icon name="chevron-right" :size="14" class="flex-none text-faint" />
                        </Link>
                    </li>
                </ul>
                <div class="space-y-2 border-t border-line px-4 py-3">
                    <Form action="/admin/rank/recalculate" method="post" v-slot="{ processing }">
                        <Button type="submit" variant="secondary" size="sm" :loading="processing"
                            >重算全部用户等级</Button
                        >
                    </Form>
                    <p class="text-xs text-faint">
                        按原站积分公式遍历全部用户，更新通过数、提交数与等级；操作可能是长任务，完成后会提示结果。
                    </p>
                </div>
            </Card>
        </div>
    </AppLayout>
</template>
