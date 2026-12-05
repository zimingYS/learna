<script setup lang="ts">
import {computed, onBeforeUnmount, onMounted, ref} from "vue";
import {RouterLink, RouterView, useRoute, useRouter} from "vue-router";
import {useAuthStore} from "../../stores/auth";
import {useAiStore} from "../../stores/ai";
import LrSearchField from "../components/LrSearchField.vue";
import SessionTimerBar from "../components/SessionTimerBar.vue";
import LrToastHost from "../components/LrToastHost.vue";

const authStore = useAuthStore();
const aiStore = useAiStore();
const router = useRouter();
const route = useRoute();
const focusMode = computed(() => route.meta.focus === true);
const isSetupPage = computed(() => route.name === "project-initialize");

const SIDEBAR_COLLAPSED_KEY = "learna.sidebar.collapsed";
const search = ref("");
const sidebarCollapsed = ref(localStorage.getItem(SIDEBAR_COLLAPSED_KEY) === "1");
const userMenuOpen = ref(false);
const userMenuRef = ref<HTMLElement | null>(null);

const navItems = [
  {
    to: "/dashboard",
    label: "工作台",
    paths: ["M4 19V5a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v14", "M8 8h8M8 12h6M8 16h4"],
  },
  {
    to: "/projects",
    label: "项目",
    paths: ["M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z"],
  },
  {
    to: "/learning-assets",
    label: "学习资产",
    paths: ["M4 19.5A2.5 2.5 0 0 1 6.5 17H20", "M6.5 3H20v18H6.5A2.5 2.5 0 0 1 4 18.5v-13A2.5 2.5 0 0 1 6.5 3Z"],
  },
  {
    to: "/sessions",
    label: "学习记录",
    paths: ["M4 7h16v14H4z", "M8 3v4M16 3v4M4 11h16"],
  },
  {
    to: "/reviews",
    label: "复习中心",
    paths: ["M3 12a9 9 0 1 0 9-9", "M3 4v5h5", "M12 8v4l3 2"],
  },
  {
    to: "/mastery",
    label: "掌握度",
    paths: ["M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18Z", "M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8Z"],
  },
  {
    to: "/analytics",
    label: "数据分析",
    paths: ["M4 20V10M10 20V4M16 20v-7M22 20H2"],
  },
  {
    to: "/assistant",
    label: "AI 助手",
    paths: ["M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2Z", "M8 10h8", "M8 13h5"],
  },
  {
    to: "/ai-drafts",
    label: "AI 建议收件箱",
    paths: ["M12 3.5 13.9 8.6 19 10.5l-5.1 1.9L12 17.5l-1.9-5.1L5 10.5l5.1-1.9Z"],
  },
  {
    to: "/settings",
    label: "设置",
    paths: ["M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z", "M10.3 3h3.4l.4 2.2 2 1.2 2.1-.8 1.7 2.9-1.6 1.6v2.4l1.6 1.6-1.7 2.9-2.1-.8-2 1.2-.4 2.2h-3.4l-.4-2.2-2-1.2-2.1.8-1.7-2.9 1.6-1.6v-2.4L3.1 8.5l1.7-2.9 2.1.8 2-1.2Z"],
  },
];

const navSections = [
  {label: "", items: [navItems[0]]},
  {label: "我的项目", items: [navItems[1]]},
  {label: "学习中心", items: [navItems[2], navItems[3], navItems[4], navItems[5]]},
  {label: "数据分析", items: [navItems[6]]},
  {label: "AI 助手", items: [navItems[7]]},
  {label: "提案中心", items: [navItems[8]]},
  {label: "设置", items: [navItems[9]]},
];

const mobileNavItems = [navItems[0], navItems[1], navItems[4], navItems[7], navItems[9]];

const displayName = computed(
  () => authStore.user?.display_name?.trim() || authStore.user?.email || "Learner",
);

const aiStatusLabel = computed(() => {
  if (aiStore.statusLoading && aiStore.status === null) return "AI 检测中";
  if (aiStore.status === null) return "AI 未知";
  return aiStore.status.available ? "AI 在线" : "AI 离线";
});

const aiStatusTone = computed(() =>
  aiStore.status?.available === true ? "online" : aiStore.status === null ? "unknown" : "offline",
);

function submitSearch(value: string): void {
  const query = value.trim();
  if (query === "") return;
  void router.push({path: "/search", query: {q: query}});
}

function toggleSidebar(): void {
  sidebarCollapsed.value = !sidebarCollapsed.value;
  localStorage.setItem(SIDEBAR_COLLAPSED_KEY, sidebarCollapsed.value ? "1" : "0");
}

function toggleUserMenu(): void {
  userMenuOpen.value = !userMenuOpen.value;
}

function logout(): void {
  authStore.logout();
  userMenuOpen.value = false;
  void router.push("/login");
}

function handleDocumentClick(event: MouseEvent): void {
  if (userMenuRef.value && !userMenuRef.value.contains(event.target as Node)) {
    userMenuOpen.value = false;
  }
}

onMounted(() => {
  void aiStore.loadStatus();
  document.addEventListener("click", handleDocumentClick);
  window.addEventListener("keydown", handleEscape);
});

onBeforeUnmount(() => {
  document.removeEventListener("click", handleDocumentClick);
  window.removeEventListener("keydown", handleEscape);
});

function handleEscape(event: KeyboardEvent): void {
  if (event.key === "Escape") userMenuOpen.value = false;
}
</script>

<template>
  <div :class="['lr-root', 'lr-shell', {'lr-shell--focus': focusMode, 'lr-shell--collapsed': sidebarCollapsed}]">
    <aside class="lr-sidebar">
      <div class="lr-brand-row">
        <RouterLink class="lr-brand" to="/dashboard" aria-label="Learna 工作台">
          <span class="lr-brand__mark">
            <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
                 stroke-linejoin="round" stroke-width="1.7" viewBox="0 0 24 24">
              <path d="M3 8.5 12 4l9 4.5-9 4.5-9-4.5Z"/>
              <path d="M7 11v4.6c0 1.3 2.2 2.4 5 2.4s5-1.1 5-2.4V11"/>
            </svg>
          </span>
          <span class="lr-brand__name">Learna</span>
        </RouterLink>
        <button class="lr-sidebar__collapse" type="button" :aria-label="sidebarCollapsed ? '展开导航' : '收起导航'" @click="toggleSidebar">
          <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
            <path :d="sidebarCollapsed ? 'm9 6 6 6-6 6' : 'm15 6-6 6 6 6'"/>
          </svg>
        </button>
      </div>

      <nav class="lr-sidebar__nav" aria-label="主导航">
        <template v-for="(section, index) in navSections" :key="index">
          <p v-if="section.label" class="lr-nav-section">{{ section.label }}</p>
          <RouterLink v-for="item in section.items" :key="item.to" :to="item.to">
            <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
                 stroke-linejoin="round" stroke-width="1.7" viewBox="0 0 24 24">
              <path v-for="path in item.paths" :key="path" :d="path"/>
            </svg>
            <span>{{ item.label }}</span>
          </RouterLink>
        </template>
      </nav>

      <p class="lr-sidebar__hint">个人学习工作空间</p>
    </aside>

    <div class="lr-main">
      <header class="lr-topbar">
        <div class="lr-topbar__search">
          <LrSearchField
            v-model="search"
            placeholder="搜索项目、任务、学习项、复习项"
            @submit="submitSearch"
          />
        </div>

        <div class="lr-topbar__actions">
          <SessionTimerBar/>
          <span :class="['lr-ai-status', `lr-ai-status--${aiStatusTone}`]">
            <span class="lr-ai-status__dot" aria-hidden="true"/>
            {{ aiStatusLabel }}
          </span>
          <RouterLink class="lr-icon-button" to="/reviews" aria-label="通知">
            <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
                 stroke-linejoin="round" stroke-width="1.7" viewBox="0 0 24 24">
              <path d="M18 8a6 6 0 0 0-12 0c0 7-3 7-3 9h18c0-2-3-2-3-9"/>
              <path d="M10 21h4"/>
            </svg>
          </RouterLink>
          <div ref="userMenuRef" class="lr-user">
            <button class="lr-user__button" type="button" :aria-expanded="userMenuOpen" @click="toggleUserMenu">
              <span class="lr-user__avatar">{{ displayName.slice(0, 1).toUpperCase() }}</span>
              <span class="lr-user__name">{{ displayName }}</span>
            </button>
            <div v-if="userMenuOpen" class="lr-user__menu" role="menu">
              <RouterLink to="/settings" role="menuitem">设置</RouterLink>
              <button type="button" role="menuitem" @click="logout">退出登录</button>
            </div>
          </div>
        </div>
      </header>

      <main class="lr-content">
        <RouterView/>
      </main>
    </div>

    <nav v-if="!isSetupPage" class="lr-mobile-nav" aria-label="移动端主导航">
      <RouterLink v-for="item in mobileNavItems" :key="item.to" :to="item.to">
        <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
             stroke-linejoin="round" stroke-width="1.7" viewBox="0 0 24 24">
          <path v-for="path in item.paths" :key="path" :d="path"/>
        </svg>
        <span>{{ item.label }}</span>
      </RouterLink>
    </nav>

    <LrToastHost/>
  </div>
</template>

<style scoped>
.lr-shell {
  display: flex;
  height: 100vh;
  min-height: 100vh;
  overflow: hidden;
}

.lr-shell--focus .lr-sidebar,
.lr-shell--focus .lr-topbar,
.lr-shell--focus .lr-mobile-nav {
  display: none;
}

.lr-shell--focus .lr-content {
  max-width: 1120px;
  padding-top: 28px;
}

.lr-sidebar {
  display: flex;
  width: var(--lr-sidebar);
  height: 100vh;
  flex-shrink: 0;
  flex-direction: column;
  overflow-y: auto;

  padding: 20px 14px;

  border-right: 1px solid var(--lr-border-soft);
  background: var(--lr-surface-muted);
  transition: width 0.18s ease;
}

.lr-brand-row {
  display: flex;
  align-items: center;
  gap: 6px;
  padding-bottom: 22px;
}

.lr-brand-row .lr-brand {
  padding: 2px 8px;
}

.lr-sidebar__collapse {
  display: flex;
  width: 28px;
  height: 28px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  margin-left: auto;
  border: 1px solid var(--lr-border-soft);
  border-radius: 6px;
  background: var(--lr-surface);
  color: var(--lr-ink-tertiary);
  cursor: pointer;
}

.lr-sidebar__collapse:hover {
  background: var(--lr-surface-muted);
  color: var(--lr-ink);
}

.lr-sidebar__collapse svg {
  width: 15px;
  height: 15px;
}

.lr-shell--collapsed .lr-sidebar {
  width: 72px;
  padding-right: 10px;
  padding-left: 10px;
}

.lr-shell--collapsed .lr-brand-row {
  justify-content: center;
}

.lr-shell--collapsed .lr-brand {
  padding: 2px;
}

.lr-shell--collapsed .lr-brand__name,
.lr-shell--collapsed .lr-sidebar__nav span,
.lr-shell--collapsed .lr-sidebar__hint {
  display: none;
}

.lr-shell--collapsed .lr-sidebar__nav a {
  justify-content: center;
  padding: 0;
}

.lr-brand {
  display: flex;
  align-items: center;
  gap: 9px;
  padding: 2px 8px 22px;
  color: var(--lr-ink);
  text-decoration: none;
}

.lr-brand__mark {
  position: relative;
  display: flex;
  width: 32px;
  height: 32px;
  align-items: center;
  justify-content: center;
  border-radius: 10px;
  background: var(--lr-brand);
  color: var(--lr-on-accent);
}

.lr-brand__mark::after {
  position: absolute;
  top: -2px;
  right: -2px;
  width: 8px;
  height: 8px;
  border: 2px solid var(--lr-surface);
  border-radius: 50%;
  background: var(--lr-accent);
  content: "";
}

.lr-brand__mark svg {
  width: 19px;
  height: 19px;
}

.lr-brand__name {
  font-size: var(--lr-text-lg);
  font-weight: 500;
}

.lr-sidebar__nav {
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.lr-sidebar__nav a {
  position: relative;
  display: flex;
  min-height: 40px;
  align-items: center;
  gap: 10px;

  padding: 0 10px;
  border-radius: var(--lr-radius-sm);

  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-base);
  text-decoration: none;
  transition: background-color 0.16s ease, color 0.16s ease;
}

.lr-sidebar__nav a.router-link-active::before {
  position: absolute;
  left: 2px;
  width: 3px;
  height: 18px;
  border-radius: 999px;
  background: var(--lr-brand);
  content: "";
}

.lr-nav-section {
  margin: 12px 10px 4px;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
  letter-spacing: 0.04em;
}

.lr-shell--collapsed .lr-nav-section {
  display: none;
}

.lr-sidebar__nav a:hover {
  border-radius: 999px;
  background: var(--lr-brand-soft);
  color: var(--lr-ink);
}

.lr-sidebar__nav a.router-link-active {
  border-radius: 999px;
  background: var(--lr-brand-soft);
  color: var(--lr-brand-strong);
  font-weight: 700;
}

.lr-sidebar__nav svg {
  width: 18px;
  height: 18px;
  flex-shrink: 0;
}

.lr-sidebar__hint {
  margin: auto 8px 0;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.lr-main {
  display: flex;
  min-width: 0;
  height: 100vh;
  flex: 1;
  flex-direction: column;
}

.lr-topbar {
  display: flex;
  flex-shrink: 0;
  height: var(--lr-topbar);
  align-items: center;
  justify-content: space-between;
  gap: 16px;

  padding: 0 28px;

  border-bottom: 1px solid var(--lr-border-soft);
  background: var(--lr-surface);
}

.lr-topbar__search {
  min-width: 0;
  flex: 1;
}

.lr-topbar__actions {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  gap: 8px;
}

.lr-ai-status {
  display: inline-flex;
  min-height: 28px;
  align-items: center;
  gap: 6px;

  padding: 0 9px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-pill);

  color: var(--lr-ink-secondary);
  font-size: var(--lr-text-xs);
  white-space: nowrap;
}

.lr-ai-status__dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--lr-ink-tertiary);
}

.lr-ai-status--online .lr-ai-status__dot {
  background: var(--lr-success);
}

.lr-ai-status--offline .lr-ai-status__dot {
  background: var(--lr-danger);
}

.lr-ai-status--unknown .lr-ai-status__dot {
  background: var(--lr-warning);
}

.lr-icon-button {
  display: flex;
  width: 34px;
  height: 34px;
  align-items: center;
  justify-content: center;

  border: 1px solid transparent;
  border-radius: var(--lr-radius-sm);

  background: transparent;
  color: var(--lr-ink-secondary);
  text-decoration: none;
}

.lr-icon-button:hover {
  background: var(--lr-surface-muted);
  color: var(--lr-ink);
}

.lr-icon-button svg {
  width: 18px;
  height: 18px;
}

.lr-user {
  position: relative;
}

.lr-user__button {
  display: inline-flex;
  min-height: 34px;
  align-items: center;
  gap: 7px;

  padding: 0 7px 0 3px;
  border: 1px solid transparent;
  border-radius: var(--lr-radius-pill);

  background: transparent;
  color: var(--lr-ink);
  cursor: pointer;
}

.lr-user__button:hover {
  background: var(--lr-surface-muted);
}

.lr-user__avatar {
  display: flex;
  width: 28px;
  height: 28px;
  align-items: center;
  justify-content: center;
  border-radius: 50%;
  background: var(--lr-brand);
  color: var(--lr-on-accent);
  font-size: var(--lr-text-xs);
  font-weight: 500;
}

.lr-user__name {
  max-width: 110px;
  overflow: hidden;
  font-size: var(--lr-text-xs);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.lr-user__menu {
  position: absolute;
  z-index: 50;
  top: calc(100% + 6px);
  right: 0;

  display: flex;
  min-width: 138px;
  flex-direction: column;
  gap: 2px;
  padding: 5px;

  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-sm);

  background: var(--lr-surface);
  box-shadow: var(--lr-shadow-md);
}

.lr-user__menu a,
.lr-user__menu button {
  padding: 8px 10px;
  border: 0;
  border-radius: 6px;

  background: transparent;
  color: var(--lr-ink-secondary);

  font-size: var(--lr-text-sm);
  text-align: left;
  text-decoration: none;
  cursor: pointer;
}

.lr-user__menu a:hover,
.lr-user__menu button:hover {
  background: var(--lr-surface-muted);
  color: var(--lr-ink);
}

.lr-content {
  overflow-y: auto;
  width: 100%;
  max-width: var(--lr-content);
  flex: 1;
  padding: 32px 36px 48px;
  margin: 0 auto;
}

.lr-mobile-nav {
  display: none;
}

@media (max-width: 900px) {
  .lr-sidebar {
    display: none;
  }

  .lr-topbar {
    height: auto;
    min-height: 58px;
    padding: 10px 14px;
  }

  .lr-topbar__actions {
    gap: 4px;
  }

  .lr-ai-status,
  .lr-user__name {
    display: none;
  }

  .lr-shell,
  .lr-main {
    height: auto;
    overflow: visible;
  }

  .lr-content {
    overflow: visible;
    padding: 18px 14px 84px;
  }

  .lr-mobile-nav {
    position: fixed;
    z-index: 80;
    right: 0;
    bottom: 0;
    left: 0;

    display: flex;
    height: 58px;

    padding: 4px 6px calc(4px + env(safe-area-inset-bottom));

    border-top: 1px solid var(--lr-border);
    background: var(--lr-surface);
  }

  .lr-mobile-nav a {
    display: flex;
    flex: 1;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;

    color: var(--lr-ink-tertiary);
    font-size: var(--lr-text-xs);
    text-decoration: none;
  }

  .lr-mobile-nav a.router-link-active {
    color: var(--lr-brand-strong);
  }

  .lr-mobile-nav svg {
    width: 20px;
    height: 20px;
  }
}
</style>
