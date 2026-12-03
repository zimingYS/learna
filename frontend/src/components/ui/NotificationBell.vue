<script setup lang="ts">
import {computed, onBeforeUnmount, onMounted, ref} from "vue";
import {describeError} from "../../api/http";
import {fetchProjects} from "../../api/projects";
import {fetchProposals} from "../../api/proposals";
import {fetchReviewItems} from "../../api/review";
import {daysUntil} from "../../views/projects/project-rules";

const rootRef = ref<HTMLElement | null>(null);
const open = ref(false);
const loading = ref(false);
const error = ref("");

const overdueReviews = ref(0);
const dueTodayReviews = ref(0);
const dueProjects = ref(0);
const pendingProposals = ref(0);

// 后端 due=today 的口径是“截至今日末”，已包含逾期项；这里减去逾期部分再展示，避免徽标重复计数。
const dueTodayOnlyReviews = computed(() =>
  Math.max(0, dueTodayReviews.value - overdueReviews.value),
);

const total = computed(
  () =>
    dueTodayReviews.value +
    dueProjects.value +
    pendingProposals.value,
);

const items = computed(() =>
  [
    {
      label: "逾期复习",
      count: overdueReviews.value,
      to: "/reviews",
      tone: "danger",
    },
    {
      label: "今日到期复习",
      count: dueTodayOnlyReviews.value,
      to: "/reviews",
      tone: "warning",
    },
    {
      label: "项目截止风险",
      count: dueProjects.value,
      to: "/projects",
      tone: "brand",
    },
    {
      label: "待处理 AI 提案",
      count: pendingProposals.value,
      to: "/proposals",
      tone: "violet",
    },
  ].filter((item) => item.count > 0),
);

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";

  const results = await Promise.allSettled([
    fetchReviewItems({due: "overdue", status: "active", page_size: 1}),
    fetchReviewItems({due: "today", status: "active", page_size: 1}),
    fetchProjects({page_size: 100}),
    fetchProposals({status: "pending", page_size: 1}),
  ]);

  const [overdue, today, projects, proposals] = results;

  overdueReviews.value = overdue.status === "fulfilled" ? overdue.value.total : 0;
  dueTodayReviews.value = today.status === "fulfilled" ? today.value.total : 0;
  pendingProposals.value = proposals.status === "fulfilled" ? proposals.value.total : 0;

  if (projects.status === "fulfilled") {
    dueProjects.value = projects.value.items.filter((project) => {
      if (project.status !== "active" || project.deadline_at === null) {
        return false;
      }
      const days = daysUntil(project.deadline_at);
      return days !== null && days <= 7;
    }).length;
  } else {
    dueProjects.value = 0;
  }

  if (results.every((result) => result.status === "rejected")) {
    const failed = results[0];
    if (failed?.status === "rejected") {
      error.value = describeError(failed.reason);
    }
  }

  loading.value = false;
}

async function toggle(): Promise<void> {
  open.value = !open.value;
  if (open.value) {
    await load();
  }
}

function close(): void {
  open.value = false;
}

function handleClickOutside(event: MouseEvent): void {
  if (rootRef.value && !rootRef.value.contains(event.target as Node)) {
    close();
  }
}

onMounted(() => {
  document.addEventListener("click", handleClickOutside);
  void load();
});

onBeforeUnmount(() => {
  document.removeEventListener("click", handleClickOutside);
});
</script>

<template>
  <div ref="rootRef" class="notification">
    <button
      class="bell-btn"
      type="button"
      aria-label="待办通知"
      :aria-expanded="open"
      @click="toggle"
    >
      <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
           stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
        <path d="M18 9a6 6 0 0 0-12 0c0 5-2 6-2 6h16s-2-1-2-6"/>
        <path d="M10 19a2 2 0 0 0 4 0"/>
      </svg>
      <span v-if="total > 0" class="badge">{{ total > 99 ? "99+" : total }}</span>
    </button>

    <div v-if="open" class="notification-pop">
      <header class="notification-head">
        <strong>待处理事项</strong>
        <button class="refresh-btn" type="button" :disabled="loading" @click="load">
          刷新
        </button>
      </header>

      <p v-if="loading" class="notification-state">加载中…</p>
      <p v-else-if="error !== ''" class="notification-state notification-state--error">
        {{ error }}
      </p>
      <p v-else-if="items.length === 0" class="notification-state">
        暂无待处理事项。
      </p>

      <ul v-else class="notification-list">
        <li v-for="item in items" :key="item.label">
          <RouterLink :to="item.to" class="notification-item" @click="close">
            <span :class="['notification-dot', `notification-dot--${item.tone}`]"/>
            <span>{{ item.label }}</span>
            <strong>{{ item.count }}</strong>
          </RouterLink>
        </li>
      </ul>
    </div>
  </div>
</template>

<style scoped>
.notification {
  position: relative;
}

.bell-btn {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;

  width: var(--control-height-default);
  height: var(--control-height-default);
  padding: 0;

  border: none;
  border-radius: 50%;

  background: var(--surface);
  box-shadow: var(--shadow-xs);
  color: var(--ink-2);
  cursor: pointer;
}

.bell-btn:hover {
  color: var(--brand-strong);
}

.bell-btn svg {
  width: 18px;
  height: 18px;
}

.badge {
  position: absolute;
  top: -2px;
  right: -2px;

  min-width: 18px;
  height: 18px;
  padding: 0 4px;

  border: 2px solid var(--canvas);
  border-radius: var(--radius-pill);

  background: var(--rose);
  color: #fff;

  font-size: 10px;
  font-weight: var(--weight-bold);
  line-height: 14px;
  text-align: center;
}

.notification-pop {
  position: absolute;
  z-index: var(--z-popover);
  top: calc(100% + 9px);
  right: 0;

  width: 280px;
  padding: 12px;

  border: 1px solid var(--line);
  border-radius: var(--radius-modal);

  background: var(--surface);
  box-shadow: var(--shadow-md);
}

.notification-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 2px 4px 8px;
  border-bottom: 1px solid var(--line);
  color: var(--ink-1);
  font-size: var(--text-caption);
}

.refresh-btn {
  min-height: var(--control-height-compact);
  padding: 2px 6px;

  border: none;
  border-radius: var(--radius-xs);

  background: transparent;
  color: var(--brand-strong);
  font-size: var(--text-micro);
  cursor: pointer;
}

.notification-state {
  margin: 12px 4px;
  color: var(--ink-3);
  font-size: var(--text-micro);
}

.notification-state--error {
  color: var(--rose-ink);
}

.notification-list {
  display: grid;
  gap: 4px;
  padding: 8px 0 0;
  margin: 0;
  list-style: none;
}

.notification-item {
  display: flex;
  align-items: center;
  gap: 8px;

  padding: 8px 6px;

  border-radius: var(--radius-control);

  color: var(--ink-2);
  font-size: var(--text-caption);
  text-decoration: none;
}

.notification-item:hover {
  background: var(--surface-muted);
}

.notification-item strong {
  margin-left: auto;
  color: var(--ink-1);
  font-size: var(--text-micro);
}

.notification-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
}

.notification-dot--danger {
  background: var(--rose);
}

.notification-dot--warning {
  background: var(--amber);
}

.notification-dot--brand {
  background: var(--brand);
}

.notification-dot--violet {
  background: var(--violet);
}

@media (max-width: 760px) {
  .bell-btn {
    width: var(--control-height-touch);
    height: var(--control-height-touch);
  }

  .notification-pop {
    right: -52px;
    width: min(280px, calc(100vw - 32px));
  }
}
</style>
