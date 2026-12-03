<script setup lang="ts">
import {RouterLink} from "vue-router";
import type {ProjectItem} from "../../../api/projects";
import type {ScheduledActivity} from "../../../api/schedule";

defineProps<{
  activity: ScheduledActivity | null;
  activityLabel: string;
  projectName: string;
  actionLabel: string;
  actionTo: string;
  dueReviewCount: number;
  nextProject: ProjectItem | null;
}>();
</script>

<template>
  <section class="today-action" aria-labelledby="today-action-title">
    <p class="action-kicker">今天先做这件事</p>

    <template v-if="activity">
      <h2 id="today-action-title">{{ activityLabel }}</h2>
      <p class="action-reason">
        来自今日计划 · {{ projectName }} · 预计 {{ activity.planned_minutes }} 分钟
      </p>
      <div class="action-actions">
        <RouterLink class="action-btn action-btn--primary" :to="actionTo">
          {{ actionLabel }}
        </RouterLink>
        <RouterLink class="action-btn" to="/today">调整今日计划</RouterLink>
      </div>
    </template>

    <template v-else-if="dueReviewCount > 0">
      <h2 id="today-action-title">先复习 {{ dueReviewCount }} 项到期内容</h2>
      <p class="action-reason">复习优先于新内容；完成后系统自动计算下次复习时间。</p>
      <div class="action-actions">
        <RouterLink class="action-btn action-btn--primary" to="/reviews">去复习</RouterLink>
        <RouterLink class="action-btn" to="/today">安排今天</RouterLink>
      </div>
    </template>

    <template v-else-if="nextProject">
      <h2 id="today-action-title">为「{{ nextProject.name }}」安排下一步</h2>
      <p class="action-reason">今天还没有计划活动。进入项目查看下一任务，或去今日计划添加。</p>
      <div class="action-actions">
        <RouterLink
          class="action-btn action-btn--primary"
          :to="`/projects/${nextProject.id}`"
        >
          进入项目
        </RouterLink>
        <RouterLink class="action-btn" to="/today">安排今天</RouterLink>
      </div>
    </template>

    <template v-else>
      <h2 id="today-action-title">先创建一个学习项目</h2>
      <p class="action-reason">项目会把规划、内容、学习记录、掌握与复习串起来。</p>
      <div class="action-actions">
        <RouterLink class="action-btn action-btn--primary" to="/projects">去创建项目</RouterLink>
      </div>
    </template>
  </section>
</template>

<style scoped>
.today-action {
  padding: 22px 24px;
  margin-bottom: 16px;

  border: 1px solid var(--brand-line);
  border-radius: var(--radius-lg);

  background: linear-gradient(135deg, #f5f9ff 0%, #ffffff 64%);
  box-shadow: var(--shadow-sm);
}

.action-kicker {
  margin: 0 0 6px;
  color: var(--brand-strong);
  font-size: 11.5px;
  font-weight: 700;
  letter-spacing: 0.4px;
}

.today-action h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 21px;
  font-weight: 700;
  line-height: 1.4;
  overflow-wrap: anywhere;
}

.action-reason {
  margin: 7px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
  line-height: 1.7;
}

.action-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: 14px;
}

.action-btn {
  display: inline-flex;
  align-items: center;

  min-height: 36px;
  padding: 0 15px;

  border: 1px solid var(--line-strong);
  border-radius: var(--radius-pill);

  background: var(--surface);
  color: var(--ink-2);

  font-size: 12.5px;
  font-weight: 650;
  text-decoration: none;
}

.action-btn--primary {
  border-color: transparent;
  background: var(--brand-strong);
  color: #fff;
}

.action-btn:hover {
  border-color: var(--brand);
  color: var(--brand-strong);
}

.action-btn--primary:hover {
  color: #fff;
  filter: brightness(1.04);
}
</style>
