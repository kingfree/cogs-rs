<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch, watchEffect } from 'vue';
import Gravatar from '../components/Gravatar.vue';
import MarkdownView from '../components/MarkdownView.vue';
import Dropdown from '../components/ui/Dropdown.vue';
import Icon from '../components/ui/Icon.vue';
import Toast from '../components/ui/Toast.vue';
import {
    applyLocaleToDom,
    DEFAULT_LOCALE,
    ensureConverter,
    isConvertedAttribute,
    isConvertedTextNode,
    isSkippedForLocale,
    readLocale,
    writeLocale,
    type Locale,
} from '../lib/chinese';

type AuthUser = {
    id: number;
    username: string;
    name: string;
    email?: string | null;
    is_admin: boolean;
};

type Category = { id: number; name: string };
type Crumb = { label: string; href?: string };
type NavItem = { label: string; href: string; icon: string; badge?: number };

const page = usePage();
const auth = computed(() => page.props.auth as AuthUser | null);
const unread = computed(() => Number(page.props.unreadMail ?? 0));
const unreadSent = computed(() => Number(page.props.unreadSent ?? 0));
const mailCount = computed(() => unread.value + unreadSent.value);
const name = computed(() => String(page.props.name ?? 'COGS'));
const canManage = computed(() => Boolean(page.props.canManage));
const live = computed(() => Number(page.props.contestLive ?? 0));
const upcoming = computed(() => Number(page.props.contestUpcoming ?? 0));
const categories = computed(() => (page.props.categories as Category[] | undefined) ?? []);
const wallpaper = computed(() => (page.props.wallpaper as string | null) || '');
const userStyle = computed(() => String(page.props.userStyle ?? 'teal'));
const navbarDark = computed(() => Boolean(page.props.navbarDark));
const tail = computed(() => String(page.props.tail ?? ''));
const toast = computed(() => {
    const flash = page.flash as { toast?: unknown };
    return typeof flash.toast === 'string' ? flash.toast : '';
});

const mobileOpen = ref(false);
const sidebarCollapsed = ref(false);
const themeOverride = ref('');
const toastOpen = ref(false);
const searchInput = ref<HTMLInputElement | null>(null);
const menuButton = ref<HTMLButtonElement | null>(null);
const drawerClose = ref<HTMLButtonElement | null>(null);
const shellRoot = ref<HTMLElement | null>(null);
const contentRoot = ref<HTMLElement | null>(null);

/** 当前界面语言：初始渲染固定 zh-CN，避免 SSR / hydration 时文案不一致。 */
const locale = ref<Locale>(DEFAULT_LOCALE);
let localeObserver: MutationObserver | null = null;
let localeFrame = 0;

const displayName = computed(() => auth.value?.name || auth.value?.username || '');

const activeStyle = computed(() => themeOverride.value || userStyle.value);
const isDark = computed(() => activeStyle.value === 'dark');
const isTraditional = computed(() => locale.value === 'zh-TW');
/** 按钮显示的是「点击后切到的语言」，所以简体时显示「繁」，繁体时显示「简」。 */
const localeActionLabel = computed(() => (isTraditional.value ? '切换为简体中文' : '切换为繁体中文'));
const localeToggleText = computed(() => (isTraditional.value ? '简' : '繁'));

const shellStyle = computed((): Record<string, string> =>
    wallpaper.value ? { '--cogs-wallpaper': `url(${wallpaper.value})` } : {},
);

const currentPath = computed(() => page.url.split('?')[0].split('#')[0]);

const navItems = computed<NavItem[]>(() => {
    const items: NavItem[] = [
        { label: '首页', href: '/', icon: 'home' },
        { label: '题目', href: '/problems', icon: 'book' },
        { label: '记录', href: '/submissions', icon: 'terminal' },
        { label: '比赛', href: '/contests', icon: 'trophy', badge: live.value || upcoming.value || undefined },
        { label: '页面', href: '/pages', icon: 'file' },
        { label: '用户', href: '/users', icon: 'users' },
        { label: '评论', href: '/comments', icon: 'message' },
    ];
    return items;
});

const routeLabels: Record<string, string> = {
    problems: '题目',
    submissions: '记录',
    contests: '比赛',
    pages: '页面',
    users: '用户',
    comments: '评论',
    mail: '信件',
    settings: '设置',
    admin: '管理',
    help: '帮助',
    login: '登录',
    register: '注册',
    password: '找回密码',
    create: '新建',
    edit: '编辑',
    import: '导入',
    random: '随机',
    recent: '最近',
    series: '系列',
    rounds: '场次',
    categories: '分类',
    groups: '用户组',
    graders: '评测机',
    privileges: '权限',
    testdata: '测试数据',
};

const crumbs = computed<Crumb[]>(() => {
    const parts = currentPath.value.split('/').filter(Boolean);
    if (!parts.length) return [{ label: '首页' }];
    const items: Crumb[] = [{ label: '首页', href: '/' }];
    let path = '';
    parts.forEach((part, index) => {
        path += `/${part}`;
        let label = routeLabels[part];
        if (!label) {
            try {
                label = decodeURIComponent(part);
            } catch {
                label = part;
            }
        }
        if (/^\d+$/.test(part)) label = `#${part}`;
        if (index === parts.length - 1) items.push({ label });
        else items.push({ label, href: path });
    });
    return items;
});

function isActive(href: string) {
    if (href === '/') return currentPath.value === '/';
    return currentPath.value === href || currentPath.value.startsWith(`${href}/`);
}

function toggleSidebar() {
    sidebarCollapsed.value = !sidebarCollapsed.value;
    if (typeof localStorage !== 'undefined') {
        localStorage.setItem('cogs.sidebar', sidebarCollapsed.value ? 'collapsed' : 'expanded');
    }
}

function openMobile() {
    mobileOpen.value = true;
}

function closeMobile(focus = true) {
    mobileOpen.value = false;
    if (focus) void nextTick(() => menuButton.value?.focus());
}

function toggleTheme() {
    if (isDark.value) {
        const next = userStyle.value === 'dark' ? 'teal' : userStyle.value;
        themeOverride.value = next;
        if (typeof localStorage !== 'undefined') localStorage.setItem('cogs.theme', next);
    } else {
        themeOverride.value = 'dark';
        if (typeof localStorage !== 'undefined') localStorage.setItem('cogs.theme', 'dark');
    }
}

function applyLocale() {
    if (typeof document === 'undefined') return;
    // 整壳应用（主内容在壳内），导航、footer、toast 一起跟随；代码块等由 applyLocaleToDom 跳过。
    applyLocaleToDom(shellRoot.value ?? contentRoot.value ?? document.body, locale.value);
}

/** 先确保目标语言的转换器已按需加载，再应用到整壳。 */
async function applyLocaleWhenReady() {
    await ensureConverter(locale.value);
    applyLocale();
}

/** 合并同一帧内的多次 DOM 变更，避免 MutationObserver 连续回调时重复遍历。 */
function scheduleLocaleApply() {
    if (typeof window === 'undefined' || localeFrame) return;
    localeFrame = window.requestAnimationFrame(() => {
        localeFrame = 0;
        void applyLocaleWhenReady();
    });
}

/** 监听主内容（Inertia 换页 / 局部刷新）与整壳新增节点，自动沿用当前 locale。 */
function observeContent() {
    if (typeof MutationObserver === 'undefined') return;

    localeObserver?.disconnect();
    localeObserver = new MutationObserver((records) => {
        // 编辑器 / 代码块内部的变更（例如 CodeMirror 每次敲键）不触发全量重跑。
        if (records.some(needsLocaleApply)) scheduleLocaleApply();
    });
    const options: MutationObserverInit = {
        subtree: true,
        childList: true,
        characterData: true,
        attributes: true,
        attributeFilter: ['placeholder', 'title', 'aria-label'],
    };
    if (contentRoot.value) localeObserver.observe(contentRoot.value, options);
    if (shellRoot.value) localeObserver.observe(shellRoot.value, options);
}

/** 这次 DOM 变更是否可能带进需要转换的文本。 */
function needsLocaleApply(record: MutationRecord): boolean {
    if (record.type === 'childList') {
        return Array.from(record.addedNodes).some((node) => !isSkippedForLocale(node));
    }
    // 转换自身写回的文本 / 属性不算新变更，避免每次应用后再空跑一遍。
    if (record.type === 'characterData') {
        return !isConvertedTextNode(record.target) && !isSkippedForLocale(record.target);
    }
    if (record.type === 'attributes') {
        return (
            !isSkippedForLocale(record.target) &&
            !isConvertedAttribute(record.target as Element, record.attributeName ?? '')
        );
    }
    return true;
}

async function toggleLocale() {
    // 首次点击时按已保存的偏好决定方向（onMounted 已经 readLocale，这里直接取反）。
    const next: Locale = locale.value === 'zh-TW' ? 'zh-CN' : 'zh-TW';
    locale.value = next;
    writeLocale(next);
    await ensureConverter(next);
    applyLocale();
}

function onKeydown(event: KeyboardEvent) {
    const target = event.target as HTMLElement | null;
    const editing =
        target?.tagName === 'INPUT' ||
        target?.tagName === 'TEXTAREA' ||
        target?.tagName === 'SELECT' ||
        target?.isContentEditable;
    if (event.key === '/' && !editing && !event.metaKey && !event.ctrlKey && !event.altKey) {
        event.preventDefault();
        searchInput.value?.focus();
        return;
    }
    if (event.key === 'Escape' && mobileOpen.value) closeMobile();
}

watch(
    toast,
    (value) => {
        if (value) toastOpen.value = true;
    },
    { immediate: true },
);

watch(mobileOpen, async (open) => {
    if (typeof document === 'undefined') return;
    document.body.style.overflow = open ? 'hidden' : '';
    if (!open) return;
    await nextTick();
    drawerClose.value?.focus();
});

watch(currentPath, () => {
    if (mobileOpen.value) mobileOpen.value = false;
    // 路由变化后重新应用一次；页面过渡期间新插入的节点由 MutationObserver 兜底。
    void nextTick(scheduleLocaleApply);
});

// 换页时 .page-view 会重建，重新把观察器挂到新的内容根节点上。
watch(contentRoot, (element) => {
    if (element) observeContent();
});

watch(userStyle, (value, previous) => {
    if (previous !== undefined && value !== previous) {
        themeOverride.value = '';
        if (typeof localStorage !== 'undefined') localStorage.removeItem('cogs.theme');
    }
});

watchEffect(() => {
    if (typeof document === 'undefined') return;
    document.documentElement.dataset.style = activeStyle.value;
});

onMounted(() => {
    if (typeof localStorage !== 'undefined') {
        sidebarCollapsed.value = localStorage.getItem('cogs.sidebar') === 'collapsed';
        const stored = localStorage.getItem('cogs.theme');
        if (stored && stored !== userStyle.value) themeOverride.value = stored;
    }

    // 初始加载：读取语言偏好（readLocale 同时同步 <html lang>），繁体时立即转换一次。
    locale.value = readLocale();
    if (locale.value === 'zh-TW') void applyLocaleWhenReady();
    observeContent();

    window.addEventListener('keydown', onKeydown);
});

onBeforeUnmount(() => {
    window.removeEventListener('keydown', onKeydown);
    localeObserver?.disconnect();
    localeObserver = null;
    if (localeFrame && typeof window !== 'undefined') window.cancelAnimationFrame(localeFrame);
    localeFrame = 0;
    if (typeof document !== 'undefined') document.body.style.overflow = '';
});
</script>

<template>
    <a class="cogs-skip" href="#main">跳到主要内容</a>
    <div ref="shellRoot" class="cogs-shell" :class="{ 'is-collapsed': sidebarCollapsed }" :style="shellStyle">
        <div v-if="mobileOpen" class="cogs-overlay" aria-hidden="true" @click="closeMobile()" />

        <aside id="cogs-sidebar" class="cogs-sidebar" :class="{ 'is-open': mobileOpen }" aria-label="主导航">
            <div class="cogs-brand-row">
                <Link href="/" class="cogs-brand" @click="closeMobile(false)">
                    <span class="cogs-brand-mark">
                        <img :src="'/cogs.png'" alt="" class="h-6 w-6 object-contain" />
                    </span>
                    <span class="cogs-brand-text">
                        <span class="cogs-brand-name">{{ name }}</span>
                        <span class="cogs-brand-sub">Online Judge</span>
                    </span>
                </Link>
                <button
                    ref="drawerClose"
                    type="button"
                    class="cogs-iconbtn lg:hidden"
                    aria-label="关闭导航菜单"
                    @click="closeMobile()"
                >
                    <Icon name="x" :size="17" />
                </button>
            </div>

            <nav class="cogs-navlist" aria-label="站点导航">
                <Link
                    v-for="item in navItems"
                    :key="item.href"
                    :href="item.href"
                    class="cogs-navlink"
                    :class="{ 'is-active': isActive(item.href) }"
                    :aria-current="isActive(item.href) ? 'page' : undefined"
                    :title="item.label"
                    @click="closeMobile(false)"
                >
                    <Icon :name="item.icon" :size="17" />
                    <span class="cogs-navlabel">{{ item.label }}</span>
                    <span v-if="item.badge" class="cogs-navbadge">{{ item.badge }}</span>
                </Link>
            </nav>

            <div v-if="categories.length" class="cogs-catblock">
                <p class="cogs-rail-heading">题库分类</p>
                <div class="cogs-catlist">
                    <Link
                        v-for="category in categories"
                        :key="category.id"
                        :href="`/problems?caid=${category.id}`"
                        class="cogs-catlink"
                        :title="category.name"
                        @click="closeMobile(false)"
                    >
                        {{ category.name }}
                    </Link>
                </div>
            </div>

            <div class="cogs-side-foot">
                <Link
                    href="/help"
                    class="cogs-navlink"
                    :class="{ 'is-active': isActive('/help') }"
                    :aria-current="isActive('/help') ? 'page' : undefined"
                    title="帮助"
                    @click="closeMobile(false)"
                >
                    <Icon name="info" :size="17" />
                    <span class="cogs-navlabel">帮助</span>
                </Link>
                <Link
                    v-if="canManage"
                    href="/admin"
                    class="cogs-navlink"
                    :class="{ 'is-active': isActive('/admin') }"
                    :aria-current="isActive('/admin') ? 'page' : undefined"
                    title="管理后台"
                    @click="closeMobile(false)"
                >
                    <Icon name="shield" :size="17" />
                    <span class="cogs-navlabel">管理后台</span>
                </Link>
                <p class="cogs-side-meta">COGS · 文件输入输出评测系统</p>
            </div>
        </aside>

        <div class="cogs-frame">
            <header class="cogs-nav" :class="{ inverse: navbarDark }">
                <div class="cogs-navinner">
                    <button
                        ref="menuButton"
                        type="button"
                        class="cogs-iconbtn lg:hidden"
                        aria-label="打开导航菜单"
                        aria-controls="cogs-sidebar"
                        :aria-expanded="mobileOpen"
                        @click="openMobile"
                    >
                        <Icon name="menu" :size="18" />
                    </button>
                    <button
                        type="button"
                        class="cogs-iconbtn hidden lg:inline-flex"
                        :aria-label="sidebarCollapsed ? '展开侧边栏' : '收起侧边栏'"
                        :aria-pressed="sidebarCollapsed"
                        @click="toggleSidebar"
                    >
                        <Icon name="panel-left" :size="17" :class="sidebarCollapsed ? 'rotate-180' : ''" />
                    </button>

                    <Link href="/" class="cogs-iconbtn sm:hidden" aria-label="返回首页">
                        <img :src="'/cogs.png'" alt="" class="h-5 w-5 object-contain" />
                    </Link>

                    <span class="truncate text-xs font-medium sm:hidden">{{ crumbs[crumbs.length - 1]?.label }}</span>

                    <nav class="cogs-crumbs hidden sm:flex" aria-label="面包屑">
                        <template v-for="(crumb, index) in crumbs" :key="index">
                            <Icon v-if="index" name="chevron-right" :size="12" class="shrink-0 text-faint" />
                            <Link v-if="crumb.href && index < crumbs.length - 1" :href="crumb.href" class="cogs-crumb">
                                {{ crumb.label }}
                            </Link>
                            <span v-else class="cogs-crumb is-current" aria-current="page">{{ crumb.label }}</span>
                        </template>
                    </nav>

                    <div class="ml-auto flex items-center gap-1">
                        <form action="/problems" method="get" class="hidden md:block" role="search">
                            <div class="cogs-search">
                                <Icon name="search" :size="14" />
                                <input
                                    id="cogs-search-input"
                                    ref="searchInput"
                                    name="key"
                                    type="search"
                                    class="cogs-search-input"
                                    placeholder="搜索题目 / PID"
                                    aria-label="搜索题目"
                                    autocomplete="off"
                                />
                                <kbd class="cogs-kbd" aria-hidden="true">/</kbd>
                            </div>
                        </form>

                        <button
                            type="button"
                            class="cogs-iconbtn"
                            :aria-label="isDark ? '切换到浅色主题' : '切换到深色主题'"
                            :aria-pressed="isDark"
                            :title="isDark ? '切换到浅色主题' : '切换到深色主题'"
                            @click="toggleTheme"
                        >
                            <Icon :name="isDark ? 'sun' : 'moon'" :size="16" />
                        </button>

                        <button
                            type="button"
                            class="cogs-iconbtn"
                            data-no-i18n
                            :aria-label="localeActionLabel"
                            :title="localeActionLabel"
                            :aria-pressed="isTraditional"
                            @click="toggleLocale"
                        >
                            <span class="text-[13px] font-semibold leading-none">{{ localeToggleText }}</span>
                        </button>

                        <Link
                            href="/mail"
                            class="cogs-iconbtn relative"
                            :aria-label="mailCount ? `信件，${mailCount} 封未读` : '信件'"
                            title="信件"
                        >
                            <Icon name="mail" :size="16" />
                            <span v-if="mailCount" class="cogs-dot" aria-hidden="true">{{
                                mailCount > 99 ? '99+' : mailCount
                            }}</span>
                        </Link>

                        <Dropdown v-if="auth" align="end" width="w-60">
                            <template #trigger="{ toggle, triggerId, menuId, expanded }">
                                <button
                                    :id="triggerId"
                                    type="button"
                                    class="cogs-iconbtn w-auto gap-1.5 px-1"
                                    :aria-label="`用户菜单：${displayName}`"
                                    aria-haspopup="menu"
                                    :aria-controls="menuId"
                                    :aria-expanded="expanded"
                                    @click="toggle"
                                >
                                    <span class="cogs-avatar">
                                        <Gravatar :email="auth.email" :size="26" />
                                    </span>
                                    <span class="hidden max-w-28 truncate text-xs font-medium sm:inline">{{
                                        displayName
                                    }}</span>
                                    <Icon name="chevron-down" :size="12" class="hidden text-faint sm:block" />
                                </button>
                            </template>
                            <template #default="{ close }">
                                <p class="dropdown-label">{{ auth.name || auth.username }}</p>
                                <Link
                                    :href="`/users/${auth.id}`"
                                    class="dropdown-item"
                                    role="menuitem"
                                    @click="close()"
                                >
                                    <Icon name="user" :size="15" />
                                    个人主页
                                </Link>
                                <Link href="/settings" class="dropdown-item" role="menuitem" @click="close()">
                                    <Icon name="settings" :size="15" />
                                    设置
                                </Link>
                                <Link href="/mail" class="dropdown-item" role="menuitem" @click="close()">
                                    <Icon name="mail" :size="15" />
                                    信件
                                    <span v-if="mailCount" class="badge badge-accent badge-sm ml-auto">{{
                                        mailCount
                                    }}</span>
                                </Link>
                                <div class="dropdown-sep" />
                                <Link
                                    href="/logout"
                                    method="post"
                                    as="button"
                                    class="dropdown-item is-danger"
                                    role="menuitem"
                                    @click="close()"
                                >
                                    <Icon name="logout" :size="15" />
                                    退出登录
                                </Link>
                            </template>
                        </Dropdown>

                        <template v-else>
                            <Link href="/login" class="btn btn-ghost btn-sm">登录</Link>
                            <Link href="/register" class="btn btn-primary btn-sm">注册</Link>
                        </template>
                    </div>
                </div>
            </header>

            <main id="main" class="cogs-main" tabindex="-1">
                <Transition name="page" mode="out-in" appear>
                    <div ref="contentRoot" :key="page.url" class="page-view">
                        <slot />
                    </div>
                </Transition>
            </main>

            <footer class="cogs-footer">
                <div class="cogs-footer-inner">
                    <MarkdownView v-if="tail" :source="tail" />
                    <p>COGS · CmYkRgB123 Online Grading System</p>
                </div>
            </footer>
        </div>

        <Toast v-model:open="toastOpen" :message="toast" variant="success" />
    </div>
</template>
