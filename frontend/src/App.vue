<script setup lang="ts">
import {computed, onBeforeUnmount, onMounted, ref, watch} from "vue";
import {RouterLink, RouterView, useRoute, useRouter} from "vue-router";
import GlobalConfirmHost from "./components/ui/GlobalConfirmHost.vue";
import GlobalSearch from "./components/ui/GlobalSearch.vue";
import NotificationBell from "./components/ui/NotificationBell.vue";
import {useAuthStore} from "./stores/auth.ts";
import {useAiStore} from "./stores/ai.ts";

const authStore = useAuthStore();
const aiStore = useAiStore();

const route = useRoute();
const router = useRouter();

// 侧栏导航：图标路径与 docs/产品需求/设计稿/UI概念图-首页仪表盘.png 保持同一线性风格
const navItems: { to: string; label: string; paths: string[] }[] = [
  {to: "/dashboard", label: "首页", paths: ["m3 10.5 9-7 9 7", "M5 9.5V20h14V9.5"]},
  {
    to: "/projects",
    label: "我的项目",
    paths: [
      "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z",
    ],
  },
  {
    to: "/today",
    label: "今日计划",
    paths: [
      "M4 6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v13a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2Z",
      "M8 3v4M16 3v4M4 10h16",
    ],
  },
  {
    to: "/reviews",
    label: "复习中心",
    paths: ["M3 12a9 9 0 1 0 9-9", "M3 4v5h5", "M12 8v4l3 2"],
  },
  {
    to: "/knowledge",
    label: "知识库",
    paths: ["M12 3 3 8l9 5 9-5-9-5Z", "M3 14l9 5 9-5"],
  },
  {
    to: "/sessions",
    label: "学习记录",
    paths: ["M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18Z", "M12 7.5V12l3 2"],
  },
  {
    to: "/reports",
    label: "数据分析",
    paths: ["M6 20v-6M12 20V6M18 20v-9", "M3 20h18"],
  },
  {
    to: "/life",
    label: "生活记录",
    paths: ["M20.5 14.5A8.5 8.5 0 1 1 9.5 3.5a7 7 0 0 0 11 11Z"],
  },
  {
    to: "/ai",
    label: "AI 助手",
    paths: [
      "M12 3.5 13.9 8.6 19 10.5l-5.1 1.9L12 17.5l-1.9-5.1L5 10.5l5.1-1.9Z",
      "M18.5 15.5l.7 1.9 1.9.7-1.9.7-.7 1.9-.7-1.9-1.9-.7 1.9-.7Z",
    ],
  },
  {
    to: "/proposals",
    label: "提案中心",
    paths: ["M9 11l3 3L22 4", "M21 12v7a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11"],
  },
  {
    to: "/settings",
    label: "设置",
    paths: [
      "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z",
      "M10.3 3h3.4l.4 2.2 2 1.2 2.1-.8 1.7 2.9-1.6 1.6v2.4l1.6 1.6-1.7 2.9-2.1-.8-2 1.2-.4 2.2h-3.4l-.4-2.2-2-1.2-2.1.8-1.7-2.9 1.6-1.6v-2.4L3.1 8.5l1.7-2.9 2.1.8 2-1.2Z",
    ],
  },
];

const secondaryNavItems: { to: string; label: string; paths: string[] }[] = [
  {
    to: "/questions",
    label: "题库",
    paths: ["M4 5h16v14H4Z", "M8 9h8M8 13h6"],
  },
  {
    to: "/question-sets",
    label: "题组",
    paths: ["M5 4h14v16H5Z", "M8 8h8M8 12h8M8 16h5"],
  },
  {
    to: "/practice",
    label: "练习中心",
    paths: ["M4 19.5V5a2 2 0 0 1 2-2h13.5", "M4 19.5A1.5 1.5 0 0 0 5.5 21H20", "M8 7h8M8 11h6"],
  },
  {
    to: "/artifacts",
    label: "全部成果",
    paths: ["M3 7l9-4 9 4-9 4-9-4Z", "M3 7v10l9 4 9-4V7", "M12 11v10"],
  },
  {
    to: "/overall-mastery",
    label: "个人总体掌握",
    paths: ["M4 19h16", "M7 16l3-5 3 3 4-7", "M4 4v15"],
  },
];

const displayName = computed(() => authStore.user?.display_name ?? "");

// 移动端底部主导航：工作台 / 项目 / 复习 / AI / 设置
const mobileNavItems = [
  {...navItems[0], label: "工作台"},
  navItems[1],
  navItems[3],
  {...navItems[8], label: "AI"},
  navItems[10],
];

const aiStatusLabel = computed(() => {
  if (aiStore.statusLoading && aiStore.status === null) return "AI 检测中";
  if (aiStore.status === null) return "AI 未检测";
  return aiStore.status.available ? "AI 在线" : "AI 离线";
});

const aiStatusTone = computed(() =>
  aiStore.status?.available === true ? "online" : aiStore.status === null ? "unknown" : "offline",
);

const initial = computed(() => displayName.value.trim().slice(0, 1).toUpperCase() || "L");

const navigationOpen = ref(false);
const menuOpen = ref(false);
const accountRef = ref<HTMLElement | null>(null);

function handleDocumentClick(event: MouseEvent): void {
  if (accountRef.value && !accountRef.value.contains(event.target as Node)) {
    menuOpen.value = false;
  }
}

function handleDocumentKeydown(event: KeyboardEvent): void {
  if (event.key === "Escape") {
    navigationOpen.value = false;
    menuOpen.value = false;
  }
}

watch(
  () => route.fullPath,
  () => {
    navigationOpen.value = false;
    menuOpen.value = false;
  },
);

onMounted(() => {
  document.addEventListener("click", handleDocumentClick);
  window.addEventListener("keydown", handleDocumentKeydown);
  void aiStore.loadStatus();
});

onBeforeUnmount(() => {
  document.removeEventListener("click", handleDocumentClick);
  window.removeEventListener("keydown", handleDocumentKeydown);
});

async function handleLogout(): Promise<void> {
  menuOpen.value = false;
  authStore.logout();
  await router.push("/login");
}
</script>

<template>
  <div class="layout" :class="{ 'layout--blank': route.meta.blank }">
    <template v-if="!route.meta.blank">
      <aside class="sidebar">
        <RouterLink class="brand" to="/dashboard" aria-label="Learna 首页">
          <span class="brand-mark">
            <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
                 stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
              <path d="M3 8.5 12 4l9 4.5-9 4.5-9-4.5Z"/>
              <path d="M7 11v4.6c0 1.3 2.2 2.4 5 2.4s5-1.1 5-2.4V11"/>
            </svg>
          </span>
          <span class="brand-name">Learna</span>
        </RouterLink>

        <button
          class="nav-toggle"
          type="button"
          aria-controls="global-navigation"
          :aria-expanded="navigationOpen"
          @click="navigationOpen = !navigationOpen"
        >
          {{ navigationOpen ? "收起导航" : "打开导航" }}
        </button>

        <nav
          id="global-navigation"
          class="sidebar-nav"
          :class="{'sidebar-nav--open': navigationOpen}"
          aria-label="全局导航"
        >
          <RouterLink v-for="item in navItems" :key="item.to" :to="item.to">
            <svg
              aria-hidden="true"
              class="nav-icon"
              fill="none"
              stroke="currentColor"
              stroke-linecap="round"
              stroke-linejoin="round"
              stroke-width="1.7"
              viewBox="0 0 24 24"
            >
              <path v-for="path in item.paths" :key="path" :d="path"/>
            </svg>
            <span>{{ item.label }}</span>
          </RouterLink>

          <p class="nav-section-label">知识资产</p>
          <RouterLink
            v-for="item in secondaryNavItems"
            :key="item.to"
            class="sidebar-nav-secondary"
            :to="item.to"
          >
            <svg
              aria-hidden="true"
              class="nav-icon"
              fill="none"
              stroke="currentColor"
              stroke-linecap="round"
              stroke-linejoin="round"
              stroke-width="1.7"
              viewBox="0 0 24 24"
            >
              <path v-for="path in item.paths" :key="path" :d="path"/>
            </svg>
            <span>{{ item.label }}</span>
          </RouterLink>
        </nav>

        <div class="sidebar-foot">
          <div v-if="authStore.isLoggedIn" class="account-chip">
            <span class="chip-avatar">{{ initial }}</span>
            <span class="chip-name">{{ displayName }}</span>
          </div>

          <RouterLink v-else class="chip-login" to="/login">登录</RouterLink>
        </div>
      </aside>
    </template>

    <div class="main">
      <template v-if="!route.meta.blank">
        <header class="topbar">
          <GlobalSearch/>

          <div class="top-actions">
            <RouterLink class="ai-status-chip" :class="`ai-status-chip--${aiStatusTone}`" to="/ai">
              <span class="ai-status-dot" aria-hidden="true"/>
              <span class="ai-status-label">{{ aiStatusLabel }}</span>
            </RouterLink>
            <NotificationBell/>
            <div ref="accountRef" class="account">
              <button
                :aria-expanded="menuOpen"
                aria-label="账户菜单"
                aria-haspopup="menu"
                class="avatar-btn"
                type="button"
                @click="menuOpen = !menuOpen"
              >
                <span class="avatar">{{ initial }}</span>
                <svg aria-hidden="true" class="chevron" fill="none" stroke="currentColor"
                     stroke-linecap="round" stroke-linejoin="round" stroke-width="2"
                     viewBox="0 0 24 24">
                  <path d="m6 9 6 6 6-6"/>
                </svg>
              </button>

              <Transition name="menu">
                <div v-if="menuOpen" class="account-menu" role="menu">
                  <p class="menu-name">{{ displayName || "未登录" }}</p>
                  <p v-if="authStore.user?.email" class="menu-mail">{{ authStore.user.email }}</p>

                  <button class="menu-item" role="menuitem" type="button" @click="handleLogout">
                    退出登录
                  </button>
                </div>
              </Transition>
            </div>
          </div>
        </header>
      </template>

      <main class="content" :class="{ 'content--blank': route.meta.blank }">
        <div class="page-frame" :class="{ 'page-frame--blank': route.meta.blank }">
          <RouterView/>
        </div>
      </main>
    </div>

    <GlobalConfirmHost/>

    <nav v-if="!route.meta.blank" class="mobile-bottom-nav" aria-label="移动端主导航">
      <RouterLink v-for="item in mobileNavItems" :key="item.to" :to="item.to">
        <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
             stroke-linejoin="round" stroke-width="1.7" viewBox="0 0 24 24">
          <path v-for="path in item.paths" :key="path" :d="path"/>
        </svg>
        <span>{{ item.label }}</span>
      </RouterLink>
    </nav>
  </div>
</template>

<style scoped>
.layout {
  display: flex;
  width: 100%;
  min-height: 100vh;
  background: var(--canvas);
}

/* ==============================
   侧栏
============================== */

.sidebar {
  position: sticky;
  top: 0;

  display: flex;
  flex-shrink: 0;
  flex-direction: column;

  width: 224px;
  height: 100vh;
  padding: 24px 14px 18px;

  border-right: 1px solid rgb(233 238 247 / 80%);
  background: var(--surface);
  overflow-y: auto;
}

.brand {
  display: flex;
  align-items: center;
  gap: 10px;

  height: 40px;
  padding: 0 8px;
  margin-bottom: 22px;

  color: var(--ink-1);
  text-decoration: none;
}

.brand-mark {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;

  width: 34px;
  height: 34px;

  border-radius: var(--radius-control);

  background: transparent;
  color: var(--brand);
}

.brand-mark svg {
  width: 24px;
  height: 24px;
}

.brand-name {
  font-size: 19px;
  font-weight: var(--weight-bold);
  letter-spacing: -0.4px;
}

.nav-toggle {
  display: none;
}

.sidebar-nav {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 4px;
}

.sidebar-nav a {
  display: flex;
  align-items: center;
  gap: 12px;

  min-height: 44px;
  padding: 0 13px;

  border-radius: var(--radius-control);

  color: var(--ink-2);
  font-size: var(--text-body-sm);
  font-weight: var(--weight-medium);
  text-decoration: none;

  transition: background-color 0.18s var(--ease), color 0.18s var(--ease);
}

.nav-icon {
  flex-shrink: 0;

  width: 18px;
  height: 18px;

  opacity: 0.78;
}

.nav-section-label {
  margin: 14px 13px 4px;
  color: var(--ink-3);
  font-size: 11px;
  font-weight: var(--weight-semibold);
  letter-spacing: 0.6px;
}

.sidebar-nav a.sidebar-nav-secondary {
  min-height: var(--control-height-secondary);
  margin-left: 12px;
  font-size: var(--text-caption);
}

.sidebar-nav a:hover {
  background: var(--surface-muted);
  color: var(--ink-1);
}

.sidebar-nav a.router-link-active {
  background: var(--brand-soft);
  color: var(--brand-strong);
  font-weight: var(--weight-semibold);
}

.sidebar-nav a.router-link-active .nav-icon {
  opacity: 1;
}

/* ==============================
   侧栏底部
============================== */

.sidebar-foot {
  display: flex;
  flex-direction: column;
  gap: 12px;

  padding-top: 14px;
}

.account-chip {
  display: flex;
  align-items: center;
  gap: 9px;

  padding: 6px 8px;

  border-radius: var(--radius-control);

  background: var(--surface-muted);
}

.chip-avatar {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;

  width: 26px;
  height: 26px;

  border-radius: 50%;

  background: var(--brand-soft);
  color: var(--brand-strong);

  font-size: var(--text-micro);
  font-weight: var(--weight-bold);
}

.chip-name {
  overflow: hidden;

  color: var(--ink-2);
  font-size: var(--text-caption);
  font-weight: var(--weight-semibold);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.chip-login {
  padding: 8px 10px;

  border-radius: var(--radius-control);

  background: var(--brand-soft);
  color: var(--brand-strong);

  font-size: var(--text-list);
  font-weight: var(--weight-semibold);
  text-decoration: none;
}

/* ==============================
   主区
============================== */

.main {
  display: flex;
  flex: 1;
  flex-direction: column;

  min-width: 0;
  min-height: 100vh;

  background: var(--canvas);
}

.topbar {
  position: sticky;
  z-index: var(--z-sticky);
  top: 0;

  display: flex;
  flex-shrink: 0;
  align-items: center;
  justify-content: space-between;
  gap: 20px;

  min-height: 66px;
  padding: 16px 40px 12px;

  background: var(--canvas);
}

.top-actions {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  gap: 10px;
}

.ai-status-chip {
  display: inline-flex;
  height: 32px;
  align-items: center;
  gap: 6px;
  padding: 0 11px;

  border: 1px solid var(--line);
  border-radius: var(--radius-pill);

  background: var(--surface);
  color: var(--ink-3);

  font-size: 11px;
  font-weight: 600;
  text-decoration: none;
}

.ai-status-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--ink-4);
}

.ai-status-chip--online .ai-status-dot {
  background: var(--green);
}

.ai-status-chip--offline .ai-status-dot {
  background: var(--rose);
}

.ai-status-chip--unknown .ai-status-dot {
  background: var(--amber);
}

.mobile-bottom-nav {
  display: none;
}

.account {
  position: relative;
}

.avatar-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;

  height: var(--control-height-default);
  padding: 0 10px 0 4px;

  border: 1px solid var(--line);
  border-radius: var(--radius-pill);

  background: var(--surface);
  cursor: pointer;

  transition: border-color 0.18s var(--ease), box-shadow 0.18s var(--ease);
}

.avatar-btn:hover {
  border-color: var(--line-strong);
  box-shadow: var(--shadow-xs);
}

.avatar {
  display: flex;
  align-items: center;
  justify-content: center;

  width: 28px;
  height: 28px;

  border-radius: 50%;

  background: var(--brand-strong);
  color: #fff;

  font-size: var(--text-micro);
  font-weight: var(--weight-bold);
}

.chevron {
  width: 13px;
  height: 13px;
  color: var(--ink-3);
}

.account-menu {
  position: absolute;
  z-index: var(--z-dropdown);
  top: calc(100% + 8px);
  right: 0;

  width: 208px;
  padding: 12px;

  border: 1px solid var(--line);
  border-radius: var(--radius-modal);

  background: var(--surface);
  box-shadow: var(--shadow-md);
}

.menu-name {
  margin: 0;
  color: var(--ink-1);
  font-size: var(--text-list);
  font-weight: var(--weight-semibold);
}

.menu-mail {
  overflow: hidden;

  margin: 3px 0 10px;

  color: var(--ink-3);
  font-size: var(--text-micro);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.menu-item {
  width: 100%;
  padding: 8px 10px;

  border: none;
  border-radius: var(--radius-control);

  background: transparent;
  color: var(--rose-ink);

  font-size: var(--text-list);
  font-weight: var(--weight-semibold);
  text-align: left;
  cursor: pointer;

  transition: background-color 0.18s var(--ease);
}

.menu-item:hover {
  background: var(--rose-soft);
}

.menu-enter-active,
.menu-leave-active {
  transition: opacity 0.14s var(--ease), transform 0.14s var(--ease);
}

.menu-enter-from,
.menu-leave-to {
  opacity: 0;
  transform: translateY(-4px);
}

.content {
  flex: 1;

  min-width: 0;
  min-height: 0;
  padding: 24px 40px 56px;
}

.page-frame {
  width: 100%;
  max-width: var(--page-width-l);
  margin: 0 auto;
}

.page-frame--blank {
  max-width: none;
}

.content--blank {
  min-height: 100vh;
  padding: 0;
}

.layout--blank .main {
  min-height: 100vh;
}

/* ==============================
   响应式
============================== */

@media (max-width: 1024px) {
  .sidebar {
    width: 208px;
  }

  .topbar {
    padding: 14px 24px 8px;
  }

  .content {
    padding: 20px 24px 44px;
  }
}

@media (max-width: 760px) {
  .mobile-bottom-nav {
    position: fixed;
    z-index: 80;
    right: 0;
    bottom: 0;
    left: 0;

    display: flex;
    height: 58px;
    align-items: stretch;

    padding: 4px 6px calc(4px + env(safe-area-inset-bottom));

    border-top: 1px solid var(--line);

    background: rgb(255 255 255 / 96%);
    box-shadow: 0 -8px 24px rgb(15 23 42 / 6%);
    backdrop-filter: blur(12px);
  }

  .mobile-bottom-nav a {
    display: flex;
    flex: 1;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;

    color: var(--ink-4);

    font-size: 10px;
    font-weight: 600;
    text-decoration: none;
  }

  .mobile-bottom-nav a.router-link-active {
    color: var(--brand-strong);
  }

  .mobile-bottom-nav svg {
    width: 20px;
    height: 20px;
  }

  .content {
    padding-bottom: 86px;
  }

  .ai-status-label {
    display: none;
  }

  .ai-status-chip {
    width: 34px;
    padding: 0;
    justify-content: center;
  }
  .layout {
    flex-direction: column;
  }

  .sidebar {
    position: static;

    flex-flow: row wrap;
    align-items: center;
    gap: 8px;

    width: 100%;
    height: auto;
    padding: 10px 12px;

    border-right: none;
    border-bottom: 1px solid var(--line);
    overflow: visible;
  }

  .brand {
    height: 44px;
    padding: 0;
    margin: 0;
  }

  .brand-name,
  .sidebar-foot {
    display: none;
  }

  .nav-toggle {
    display: inline-flex;
    min-height: 44px;
    align-items: center;
    justify-content: center;
    margin-left: auto;
    padding: 0 14px;

    border: 1px solid var(--line-strong);
    border-radius: var(--radius-control);

    background: var(--surface);
    color: var(--ink-2);
    font-size: var(--text-caption);
    font-weight: var(--weight-semibold);
    cursor: pointer;
  }

  .nav-toggle:hover,
  .nav-toggle[aria-expanded="true"] {
    background: var(--brand-soft);
    color: var(--brand-strong);
  }

  .sidebar-nav {
    display: none;
    flex: 0 0 100%;
    order: 3;
    gap: 4px;
    padding-top: 8px;
    border-top: 1px solid var(--line);
  }

  .sidebar-nav--open {
    display: flex;
  }

  .sidebar-nav a,
  .sidebar-nav a.sidebar-nav-secondary {
    min-height: 44px;
    padding: 0 13px;
    font-size: var(--text-body-sm);
  }

  .nav-section-label {
    margin-top: 10px;
  }

  .topbar {
    gap: 12px;
    min-height: 52px;
    padding: 10px 16px 0;
  }

  .top-actions {
    gap: 8px;
  }

  .avatar-btn {
    width: 44px;
    height: 44px;
    justify-content: center;
    padding: 0;
  }

  .chevron {
    display: none;
  }

  .content {
    padding: 16px 16px 32px;
  }
}
</style>
