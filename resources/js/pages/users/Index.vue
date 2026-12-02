<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Badge from '../../components/ui/Badge.vue';
import Button from '../../components/ui/Button.vue';
import DataTable from '../../components/ui/DataTable.vue';
import Field from '../../components/ui/Field.vue';
import Gravatar from '../../components/Gravatar.vue';
import Input from '../../components/ui/Input.vue';
import PageHeader from '../../components/ui/PageHeader.vue';
import Pagination from '../../components/ui/Pagination.vue';
import Select from '../../components/ui/Select.vue';

type UserRow = {
    id: number;
    name: string;
    username: string;
    email?: string | null;
    real_name?: string | null;
    group_id?: number;
    grade: number;
    accepted: number;
    submitted: number;
};

const props = defineProps<{
    users: {
        data: UserRow[];
        links: { url: string | null; label: string; active: boolean }[];
        total?: number;
        current_page?: number;
        last_page?: number;
    };
    groups?: { id: number; name: string }[];
    filters?: { gid?: number | null; key?: string | null; rank?: string | null; order?: string | null };
    canViewUser?: boolean;
}>();

const canViewUser = computed(() => Boolean(props.canViewUser));
const total = computed(() => props.users.total ?? props.users.data.length);
const paginationLinks = computed(() => props.users.links);
const groupList = computed(() => props.groups ?? []);

const keyword = ref(props.filters?.key ?? '');
const gid = ref(props.filters?.gid ? String(props.filters.gid) : '');
const rank = ref(props.filters?.rank ?? '');
const order = ref(props.filters?.order === 'asc' ? 'asc' : 'desc');

const groupOptions = computed(() => [
    { label: '全部分组', value: '' },
    ...groupList.value.map((group) => ({ label: group.name, value: String(group.id) })),
]);

const rankOptions = [
    { label: '积分', value: '' },
    { label: 'UID', value: 'uid' },
    { label: '昵称', value: 'nickname' },
    { label: '通过次数', value: 'accepted' },
    { label: '阅读权限', value: 'readforce' },
];

const orderOptions = [
    { label: '降序', value: 'desc' },
    { label: '升序', value: 'asc' },
];

function groupName(id?: number) {
    if (!id) return '未分组';
    return groupList.value.find((group) => group.id === id)?.name ?? '分组 ' + id;
}

function applyFilters() {
    const params: Record<string, string> = {};
    if (keyword.value.trim()) params.key = keyword.value.trim();
    if (gid.value) params.gid = gid.value;
    if (rank.value) params.rank = rank.value;
    params.order = order.value;
    router.get('/users', params, { preserveState: true, preserveScroll: true });
}

function resetFilters() {
    keyword.value = '';
    gid.value = '';
    rank.value = '';
    order.value = 'desc';
    router.get('/users', {}, { preserveState: true, preserveScroll: true });
}

function onSort(payload: { key: string; direction: 'asc' | 'desc' }) {
    rank.value = payload.key === 'grade' ? '' : payload.key;
    order.value = payload.direction;
    applyFilters();
}

const sortKey = computed(() => (rank.value === '' ? 'grade' : rank.value));
const sortDirection = computed(() => (order.value === 'asc' ? 'asc' : 'desc'));

type TableColumn = {
    key: string;
    label: string;
    width?: string;
    align?: 'left' | 'center' | 'right';
    sortable?: boolean;
};

const columns = computed<TableColumn[]>(() => {
    const list: TableColumn[] = [
        { key: 'uid', label: 'UID', width: '88px', align: 'right', sortable: true },
        { key: 'user', label: '用户' },
        { key: 'group', label: '分组', width: '150px' },
        { key: 'grade', label: '积分', width: '96px', align: 'right', sortable: true },
        { key: 'accepted', label: '通过', width: '88px', align: 'right', sortable: true },
        { key: 'submitted', label: '提交', width: '88px', align: 'right' },
    ];
    if (canViewUser.value) {
        list.splice(3, 0, { key: 'real_name', label: '真实姓名', width: '130px', sortable: false });
    }
    return list;
});
</script>

<template>
    <AppLayout>
        <PageHeader
            title="用户"
            eyebrow="Users"
            description="按积分、UID、昵称、分组与通过次数检索站内用户。"
        >
            <template #meta>
                <div class="mt-2 flex flex-wrap items-center gap-2 text-xs text-muted">
                    <Badge variant="neutral">共 {{ total }} 位用户</Badge>
                    <Badge v-if="users.current_page && users.last_page" variant="outline">
                        第 {{ users.current_page }} / {{ users.last_page }} 页
                    </Badge>
                    <span v-if="!canViewUser">当前账号只能查看公开昵称；真实姓名需要「用户查看」权限。</span>
                </div>
            </template>
        </PageHeader>

        <form class="mb-4 flex flex-wrap items-end gap-2 sm:gap-3" role="search" @submit.prevent="applyFilters">
            <Field label="关键词" class="min-w-0 w-full sm:w-56">
                <Input v-model="keyword" name="key" type="search" placeholder="UID / 用户名 / 昵称" autocomplete="off" />
            </Field>
            <Field label="分组" class="min-w-0 w-full sm:w-40">
                <Select v-model="gid" name="gid" :options="groupOptions" />
            </Field>
            <Field label="排序字段" class="min-w-0 w-full sm:w-36">
                <Select v-model="rank" name="rank" :options="rankOptions" />
            </Field>
            <Field label="排序方向" class="min-w-0 w-full sm:w-32">
                <Select v-model="order" name="order" :options="orderOptions" />
            </Field>
            <Button type="submit" variant="secondary" icon="search" class="self-end">检索</Button>
            <Button type="button" variant="ghost" class="self-end" @click="resetFilters">重置</Button>
        </form>

        <DataTable
            :columns="columns"
            :rows="users.data"
            row-key="id"
            :sort-key="sortKey"
            :sort-direction="sortDirection"
            :empty-title="keyword || gid || rank ? '没有符合条件的用户' : '还没有用户'"
            empty-description="调整关键词或分组后重试；已注册用户会出现在这里。"
            caption="用户列表"
            @sort-change="onSort"
        >
            <template #cell-uid="{ row }">
                <span class="tnum text-muted">#{{ row.id }}</span>
            </template>
            <template #cell-user="{ row }">
                <div class="flex min-w-0 items-center gap-2">
                    <Gravatar v-if="canViewUser && row.email" :email="row.email" :size="24" />
                    <div class="min-w-0">
                        <Link :href="'/users/' + row.id" class="font-medium text-ink hover:text-accent">
                            {{ row.name || row.username }}
                        </Link>
                        <p class="truncate text-xs text-faint">@{{ row.username }}</p>
                    </div>
                </div>
            </template>
            <template #cell-real_name="{ row }">
                <span class="text-sm">{{ row.real_name || '—' }}</span>
            </template>
            <template #cell-group="{ row }">
                <span class="text-sm text-muted">{{ groupName(row.group_id) }}</span>
            </template>
            <template #cell-grade="{ row }">
                <span class="tnum font-medium">{{ row.grade }}</span>
            </template>
            <template #cell-accepted="{ row }">
                <span class="tnum">{{ row.accepted }}</span>
            </template>
            <template #cell-submitted="{ row }">
                <span class="tnum text-muted">{{ row.submitted }}</span>
            </template>
        </DataTable>

        <Pagination v-if="paginationLinks.length" class="mt-4" :links="paginationLinks" aria-label="用户分页" />
    </AppLayout>
</template>
