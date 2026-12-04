<script setup lang="ts">
import {ref} from "vue";
import {showLrToast} from "../components/lrToast";
import LrBadge from "../components/LrBadge.vue";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrDiffView from "../components/LrDiffView.vue";
import LrDialog from "../components/LrDialog.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrPageHeader from "../components/LrPageHeader.vue";
import LrSkeleton from "../components/LrSkeleton.vue";
import LrStatCard from "../components/LrStatCard.vue";
import LrTabs from "../components/LrTabs.vue";
import LrTimeline from "../components/LrTimeline.vue";

const activeTab = ref("overview");
const dialogOpen = ref(false);

const timeline = [
  {
    id: "1",
    time: "今天 10:20",
    title: "新增自评 L3",
    description: "用户自评，不会自动改变当前认定。",
    tone: "info" as const,
  },
  {
    id: "2",
    time: "昨天 18:00",
    title: "系统评价 L2",
    description: "规则引擎评价，不直接改变当前认定。",
    tone: "neutral" as const,
  },
  {
    id: "3",
    time: "12-01 09:00",
    title: "确认认定 L2",
    description: "用户确认 AI 草案后写入认定事件。",
    tone: "success" as const,
  },
];
</script>

<template>
  <div class="lr-page">
    <LrPageHeader
      eyebrow="阶段 B · 设计系统"
      title="Learna 学习操作系统"
      description="温暖纸张、墨绿学习助手、任务优先。这个页面仅用于验证设计令牌与基础组件，不进入正式主导航。"
    >
      <template #actions>
        <LrButton variant="secondary" @click="showLrToast('已保存设计预览')">次要操作</LrButton>
        <LrButton variant="primary" @click="showLrToast('已创建示例', 'success')">主操作</LrButton>
      </template>
    </LrPageHeader>

    <div class="lr-grid-3">
      <LrStatCard label="今日任务" value="6" hint="待执行 3 · 已完成 3"/>
      <LrStatCard label="到期复习" value="12" hint="今日范围内到期" tone="info"/>
      <LrStatCard label="逾期复习" value="3" hint="只生成建议，不自动改期" tone="warning"/>
    </div>

    <LrCard>
      <div class="preview-head">
        <h2>状态与操作</h2>
        <div class="preview-badges">
          <LrBadge tone="success" dot>已掌握</LrBadge>
          <LrBadge tone="info">学习中</LrBadge>
          <LrBadge tone="warning">待确认</LrBadge>
          <LrBadge tone="danger">已逾期</LrBadge>
          <LrBadge tone="neutral">未开始</LrBadge>
        </div>
      </div>

      <div class="preview-row">
        <LrButton variant="primary">开始学习</LrButton>
        <LrButton variant="secondary">编辑</LrButton>
        <LrButton variant="ghost">更多</LrButton>
        <LrButton variant="danger">删除</LrButton>
        <LrButton variant="primary" loading>保存中</LrButton>
        <LrButton variant="secondary" disabled>禁用</LrButton>
      </div>
    </LrCard>

    <LrCard>
      <h2>分区 Tab</h2>
      <LrTabs
        v-model="activeTab"
        :tabs="[
          {value: 'overview', label: '概览'},
          {value: 'goals', label: '目标与阶段'},
          {value: 'tasks', label: '任务'},
          {value: 'mastery', label: '掌握度', badge: '2'},
          {value: 'reviews', label: '复习'},
          {value: 'ai', label: 'AI 建议', badge: '1'},
        ]"
      />
    </LrCard>

    <div class="lr-grid-2">
      <LrCard>
        <h2>评价历史</h2>
        <LrTimeline :items="timeline"/>
      </LrCard>
      <LrCard>
        <h2>AI 草案差异</h2>
        <LrDiffView
          current-value="未认定"
          suggested-value="L2 · 理解"
          reason="最近 3 次练习正确率 70%，证据充分度中等。"
          target-label="高数第 5 章错题回顾"
        />
        <div class="preview-row">
          <LrButton variant="primary" size="sm" @click="dialogOpen = true">确认写入</LrButton>
          <LrButton variant="ghost" size="sm">编辑后确认</LrButton>
          <LrButton variant="ghost" size="sm">拒绝</LrButton>
        </div>
      </LrCard>
    </div>

    <div class="lr-grid-2">
      <LrCard>
        <h2>空状态</h2>
        <LrEmptyState
          title="今天还没有学习记录"
          description="从一个任务开始，完成后会生成学习记录并进入复习队列。"
          compact
        >
          <template #actions>
            <LrButton variant="primary" size="sm">去学习</LrButton>
          </template>
        </LrEmptyState>
      </LrCard>
      <LrCard>
        <h2>错误与加载</h2>
        <LrErrorState message="网络连接中断，已保留上次加载的数据。" @retry="showLrToast('正在重试')"/>
        <div class="skeleton-demo">
          <LrSkeleton :height="18" width="62%"/>
          <LrSkeleton :height="14" width="84%"/>
          <LrSkeleton :height="14" width="44%"/>
        </div>
      </LrCard>
    </div>

    <LrDialog
      :open="dialogOpen"
      title="确认写入 AI 草案"
      description="确认后将追加一条认定事件，不会覆盖历史记录。"
      confirm-label="确认写入"
      @close="dialogOpen = false"
      @confirm="dialogOpen = false; showLrToast('草案已写入')"
    >
      <LrDiffView current-value="当前认定：未认定" suggested-value="建议认定：L2 · 理解" reason="规则系统评价 + 学习证据。"/>
    </LrDialog>
  </div>
</template>

<style scoped>
.preview-head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  margin-bottom: 14px;
}

.preview-head h2,
.lr-card h2 {
  margin: 0 0 10px;
  color: var(--lr-ink);
  font-size: var(--lr-text-base);
  font-weight: 700;
}

.preview-head h2 {
  margin-bottom: 0;
}

.preview-badges,
.preview-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}

.preview-row {
  margin-top: 14px;
}

.skeleton-demo {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin-top: 16px;
}
</style>
