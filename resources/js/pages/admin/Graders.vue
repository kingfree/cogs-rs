<script setup lang="ts">
import { Form, router, usePoll } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';
import Alert from '../../components/ui/Alert.vue';
import Badge from '../../components/ui/Badge.vue';
import Button from '../../components/ui/Button.vue';
import Card from '../../components/ui/Card.vue';
import DataTable from '../../components/ui/DataTable.vue';
import Dialog from '../../components/ui/Dialog.vue';
import Field from '../../components/ui/Field.vue';
import Input from '../../components/ui/Input.vue';
import PageHeader from '../../components/ui/PageHeader.vue';

type GraderRow = {
    id: number;
    address: string;
    memo?: string | null;
    enabled: boolean;
    priority: number;
    pid?: number | null;
    last_heartbeat_at?: number | null;
    last_error?: string | null;
    online: boolean;
};

const props = defineProps<{
    graders: GraderRow[];
    toolchain: string;
    backend: string;
}>();

usePoll(3000, { only: ['graders'] });

const onlineCount = computed(() => props.graders.filter((grader) => grader.online).length);
const offlineCount = computed(() => props.graders.length - onlineCount.value);

const columns = [
    { key: 'status', label: '状态', width: '120px' },
    { key: 'address', label: '地址' },
    { key: 'priority', label: '优先级', align: 'right' as const, width: '88px' },
    { key: 'pid', label: 'PID', align: 'right' as const, width: '88px' },
    { key: 'heartbeat', label: '心跳', align: 'right' as const, width: '172px' },
    { key: 'actions', label: '操作', align: 'right' as const, width: '232px' },
];

function when(ts?: number | null) {
    if (!ts) return '—';
    return new Date(ts * 1000).toLocaleString();
}

function refresh() {
    router.reload({ only: ['graders'] });
}

const pending = ref<GraderRow | null>(null);
const deleting = ref(false);

const confirmOpen = computed({
    get: () => pending.value !== null,
    set: (open: boolean) => {
        if (!open) pending.value = null;
    },
});

const confirmDescription = computed(() =>
    pending.value
        ? '确定删除评测机 ' + pending.value.address + ' 吗？删除后不会再派发任务，正在运行的心跳会停止。'
        : '',
);

function askDelete(grader: GraderRow) {
    pending.value = grader;
}

function confirmDelete() {
    const grader = pending.value;
    if (!grader) return;
    deleting.value = true;
    router.post(
        '/admin/graders/' + grader.id + '/delete',
        {},
        {
            preserveScroll: true,
            onFinish: () => {
                deleting.value = false;
            },
            onSuccess: () => {
                pending.value = null;
            },
        },
    );
}
</script>

<template>
    <AppLayout>
        <PageHeader
            title="评测机"
            eyebrow="Admin · Graders"
            description="评测机启动后会心跳并拉取 Pending 提交；状态每 3 秒自动刷新。"
        >
            <template #meta>
                <div class="mt-2 flex flex-wrap items-center gap-2">
                    <Badge variant="success" dot>{{ onlineCount }} 台在线</Badge>
                    <Badge variant="neutral">{{ offlineCount }} 台离线</Badge>
                    <Badge variant="outline">后端 {{ backend }}</Badge>
                </div>
            </template>
            <template #actions>
                <Button variant="secondary" icon="refresh" @click="refresh">刷新状态</Button>
            </template>
        </PageHeader>

        <div class="space-y-6">
            <DataTable
                :columns="columns"
                :rows="graders"
                row-key="id"
                empty-title="还没有配置评测机"
                empty-description="在下方添加一台评测机（本地 WSL 可填 wsl），然后点「启动」。"
                caption="评测机列表"
            >
                <template #cell-status="{ row }">
                    <Badge :variant="row.online ? 'success' : 'neutral'" :dot="row.online">
                        {{ row.online ? '在线' : '离线' }}
                    </Badge>
                    <p class="mt-1 text-xs text-faint">{{ row.enabled ? '已启用' : '已停用' }}</p>
                </template>
                <template #cell-address="{ row }">
                    <code class="text-sm">{{ row.address }}</code>
                    <p v-if="row.memo" class="mt-0.5 text-xs text-faint">{{ row.memo }}</p>
                    <p v-if="row.last_error" class="mt-1 line-clamp-2 text-xs text-danger" :title="row.last_error">
                        {{ row.last_error }}
                    </p>
                </template>
                <template #cell-priority="{ row }">
                    <span class="tnum">{{ row.priority }}</span>
                </template>
                <template #cell-pid="{ row }">
                    <span class="tnum text-muted">{{ row.pid || '—' }}</span>
                </template>
                <template #cell-heartbeat="{ row }">
                    <span class="tnum text-xs text-muted">{{ when(row.last_heartbeat_at) }}</span>
                </template>
                <template #cell-actions="{ row }">
                    <div class="flex flex-wrap justify-end gap-1">
                        <Form :action="'/admin/graders/' + row.id + '/start'" method="post">
                            <Button type="submit" variant="secondary" size="sm" :disabled="row.online">启动</Button>
                        </Form>
                        <Form :action="'/admin/graders/' + row.id + '/stop'" method="post">
                            <Button type="submit" variant="secondary" size="sm" :disabled="!row.online">停止</Button>
                        </Form>
                        <Button variant="ghost" size="sm" @click="askDelete(row)">删除</Button>
                    </div>
                </template>
            </DataTable>

            <div class="grid gap-6 xl:grid-cols-2">
                <Form action="/admin/graders" method="post" class="space-y-4" v-slot="{ errors, processing }">
                    <Card title="添加评测机" description="新评测机默认启用，启动后由后端派生子进程。">
                        <div class="space-y-4">
                            <Field label="地址" required :error="errors.address" hint="本地 WSL 填 wsl；远程评测机填 host:port。">
                                <Input name="address" required placeholder="wsl" autocomplete="off" />
                            </Field>
                            <Field label="备注" :error="errors.memo" hint="写清机器用途，例如「校赛专用」">
                                <Input name="memo" autocomplete="off" />
                            </Field>
                            <Field label="优先级" :error="errors.priority" hint="数值越大越先拉取任务，默认 0。">
                                <Input name="priority" type="number" :model-value="0" />
                            </Field>
                            <div class="space-y-1.5">
                                <label class="flex items-center gap-2 text-sm">
                                    <input type="checkbox" name="enabled" value="1" checked />
                                    添加后立即启用
                                </label>
                                <p class="text-xs text-faint">停用后不会派发任务，但记录会保留。</p>
                            </div>
                        </div>
                        <template #footer>
                            <Button type="submit" variant="primary" :loading="processing">添加评测机</Button>
                        </template>
                    </Card>
                </Form>

                <Card title="工具链" description="当前评测机可用的编译器与运行时信息（只读）。">
                    <pre class="max-h-80 overflow-auto rounded-cogs border border-line bg-surface-2 p-3 font-mono text-xs leading-relaxed text-muted">{{ toolchain }}</pre>
                    <Alert class="mt-4" variant="info" title="排错提示">
                        启动失败时先看这里的工具链输出；WSL 模式需要已安装对应的编译器与沙箱依赖。
                    </Alert>
                </Card>
            </div>
        </div>

        <Dialog v-model="confirmOpen" title="删除评测机" :description="confirmDescription" size="sm">
            <p class="text-sm text-muted">删除不会清理已经完成的评测记录；操作不可撤销。</p>
            <template #footer="{ close }">
                <Button variant="secondary" @click="close">取消</Button>
                <Button variant="danger" :loading="deleting" @click="confirmDelete">删除</Button>
            </template>
        </Dialog>
    </AppLayout>
</template>
