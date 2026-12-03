<script setup lang="ts">
import {RouterLink} from "vue-router";
import type {AnalyticsDailyPoint} from "../../../api/analytics";

interface DashboardMetricData {
  todayGoal: number;
  todayMinutes: number;
  todayRatio: number;
  weekMinutes: number;
  weekPoints: AnalyticsDailyPoint[];
  weekActiveDays: number;
  weekMax: number;
  masteryPercent: number | null;
  masteryTotal: number;
  donutLegend: {level: number; count: number; color: string}[];
  projectRate: number;
  completedCount: number;
  liveProjectCount: number;
}

defineProps<{metrics: DashboardMetricData}>();
</script>

<template>
  <section class="stat-grid" aria-label="学习概览">
    <article class="stat-card">
      <div class="stat-head">
        <span class="stat-icon stat-icon--brand">
          <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
               stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
            <circle cx="12" cy="12" r="9"/>
            <path d="M12 7v5l3 2"/>
          </svg>
        </span>
        <span class="stat-label">今日学习</span>
      </div>
      <p v-if="metrics.todayGoal > 0" class="stat-value">
        {{ metrics.todayMinutes }}<span class="stat-unit">/ {{ metrics.todayGoal }} 分钟</span>
      </p>
      <p v-else class="stat-value stat-value--unset">尚未设置今日目标</p>
      <div v-if="metrics.todayGoal > 0" class="stat-bar">
        <span :style="{width: `${metrics.todayRatio}%`}"/>
      </div>
      <p class="stat-caption">
        {{ metrics.todayGoal > 0
          ? `已完成 ${metrics.todayRatio}% 的今日目标`
          : "可在今日计划中设置目标" }}
      </p>
    </article>

    <article class="stat-card">
      <div class="stat-head">
        <span class="stat-icon stat-icon--green">
          <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
               stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
            <path d="m20 6-11 11-5-5"/>
          </svg>
        </span>
        <span class="stat-label">本周学习</span>
      </div>
      <p class="stat-value">{{ metrics.weekMinutes }}<span class="stat-unit">分钟</span></p>
      <div class="mini-bars" aria-hidden="true">
        <span
          v-for="point in metrics.weekPoints"
          :key="point.date"
          :class="['mini-bar', {'mini-bar--empty': point.minutes === 0}]"
          :style="{height: `${Math.max(12, Math.round((point.minutes / metrics.weekMax) * 100))}%`}"
        />
      </div>
      <p class="stat-caption">近 7 天 · 活跃 {{ metrics.weekActiveDays }} 天</p>
    </article>

    <article class="stat-card">
      <div class="stat-head">
        <span class="stat-icon stat-icon--amber">
          <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
               stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
            <path d="m12 3 2.7 5.5 6.1.9-4.4 4.3 1 6.1-5.4-2.9-5.4 2.9 1-6.1L3.2 9.4l6.1-.9Z"/>
          </svg>
        </span>
        <span class="stat-label">掌握度参考</span>
      </div>
      <p v-if="metrics.masteryPercent !== null" class="stat-value">
        {{ metrics.masteryPercent }}<span class="stat-unit">%</span>
      </p>
      <p v-else class="stat-value stat-value--unset">尚未形成掌握度数据</p>
      <div class="mastery-strip">
        <span
          v-for="item in metrics.donutLegend"
          :key="item.level"
          :style="{
            width: `${(item.count / (metrics.masteryTotal || 1)) * 100}%`,
            background: item.color,
          }"
        />
      </div>
      <p class="stat-caption">
        基于 {{ metrics.masteryTotal }} 份总体快照的均值
        <RouterLink class="caption-link" to="/overall-mastery">查看</RouterLink>
      </p>
    </article>

    <article class="stat-card">
      <div class="stat-head">
        <span class="stat-icon stat-icon--violet">
          <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
               stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
            <path d="M8 21h8M12 17v4M7 4h10v5a5 5 0 0 1-10 0Z"/>
            <path d="M7 6H4v2a3 3 0 0 0 3 3M17 6h3v2a3 3 0 0 1-3 3"/>
          </svg>
        </span>
        <span class="stat-label">已完成项目占比</span>
      </div>
      <p class="stat-value">{{ metrics.projectRate }}<span class="stat-unit">%</span></p>
      <div class="stat-bar stat-bar--violet">
        <span :style="{width: `${metrics.projectRate}%`}"/>
      </div>
      <p class="stat-caption">
        已完成 {{ metrics.completedCount }} / {{ metrics.liveProjectCount }} 个项目
      </p>
    </article>
  </section>
</template>

<style scoped>
.stat-grid {
  display: grid;
  gap: 16px;
  grid-template-columns: repeat(4, 1fr);

  margin-bottom: 16px;
}

.stat-card {
  position: relative;
  display: flex;
  overflow: hidden;
  flex-direction: column;

  padding: 20px 22px 17px;

  border-radius: var(--radius-lg);

  background: var(--surface);
  box-shadow: var(--shadow-sm);
}

.stat-card::after {
  position: absolute;
  top: -34px;
  right: -26px;

  width: 96px;
  height: 96px;

  border-radius: 50%;

  background: radial-gradient(circle, rgb(59 130 246 / 7%), transparent 68%);
  content: "";
}

.stat-head {
  display: flex;
  align-items: center;
  gap: 10px;
}

.stat-icon {
  display: flex;
  align-items: center;
  justify-content: center;

  width: 30px;
  height: 30px;

  border-radius: 10px;
}

.stat-icon svg {
  width: 17px;
  height: 17px;
}

.stat-icon--brand {
  background: var(--brand-soft);
  color: var(--brand);
}

.stat-icon--green {
  background: var(--green-soft);
  color: var(--green);
}

.stat-icon--amber {
  background: var(--amber-soft);
  color: var(--amber);
}

.stat-icon--violet {
  background: var(--violet-soft);
  color: var(--violet);
}

.stat-label {
  color: var(--ink-3);
  font-size: 13px;
  font-weight: 500;
}

.stat-value {
  margin: 16px 0 11px;

  color: var(--ink-1);
  font-size: 34px;
  font-weight: 760;
  letter-spacing: -1px;
  line-height: 1;
}

.stat-unit {
  margin-left: 5px;

  color: var(--ink-4);
  font-size: 12.5px;
  font-weight: 500;
  letter-spacing: 0;
}

.stat-bar {
  overflow: hidden;

  height: 7px;
  margin-bottom: 10px;

  border-radius: var(--radius-pill);

  background: var(--surface-sunken);
}

.stat-bar span {
  display: block;
  height: 100%;

  border-radius: var(--radius-pill);

  background: var(--brand-grad);
}

.stat-bar--violet span {
  background: linear-gradient(90deg, #a78bfa, var(--violet));
}

.mini-bars {
  display: flex;
  align-items: flex-end;
  gap: 5px;

  height: 34px;
  margin-bottom: 10px;
}

.mini-bar {
  flex: 1;

  min-height: 4px;

  border-radius: 4px 4px 2px 2px;

  background: linear-gradient(180deg, #7ce0a8, #22a95a);
}

.mini-bar--empty {
  min-height: 4px;
  height: 4px !important;
  background: var(--surface-sunken);
}

.mastery-strip {
  display: flex;
  overflow: hidden;

  height: 7px;
  margin-bottom: 10px;

  border-radius: var(--radius-pill);

  background: var(--surface-sunken);
}

.mastery-strip span {
  height: 100%;
}

.stat-caption {
  margin: auto 0 0;
  padding-top: 8px;
  color: var(--ink-4);
  font-size: 11.5px;
}

.caption-link {
  margin-left: 4px;
  color: var(--brand-strong);
  font-weight: 650;
  text-decoration: none;
}

.caption-link:hover {
  text-decoration: underline;
}

@media (max-width: 980px) {
  .stat-grid {
    grid-template-columns: repeat(2, 1fr);
  }
}

@media (max-width: 720px) {
  .stat-grid {
    grid-template-columns: 1fr;
  }
}
</style>
