<script setup lang="ts">
import {computed} from "vue";
import type {
  ProposalItem,
  RoadmapChangePayload,
  ScheduleChangePayload,
} from "../../api/proposals";

const props = defineProps<{proposal: ProposalItem}>();

interface DiffRow {
  label: string;
  before: string;
  after: string;
}

function formatDateTime(value: string | null): string {
  if (!value) return "保持不变";
  return value.slice(0, 16).replace("T", " ");
}

function formatValue(value: unknown): string {
  if (value === null || value === undefined || value === "") return "—";
  if (Array.isArray(value)) return `${value.length} 项`;
  if (typeof value === "object") return "已设置";
  return String(value);
}

const rows = computed<DiffRow[]>(() => {
  const proposal = props.proposal;
  if (proposal.proposal_type === "roadmap_change") {
    const payload = proposal.payload as RoadmapChangePayload;
    const rows: DiffRow[] = [
      {label: "新建任务", before: "无", after: payload.title || "未命名任务"},
    ];
    if (payload.description) {
      rows.push({label: "任务描述", before: "无", after: payload.description});
    }
    rows.push({
      label: "所属阶段",
      before: "未指定",
      after: payload.stage_id ? "指定阶段（按项目阶段关联）" : "未指定",
    });
    rows.push({
      label: "优先级",
      before: "默认 P3",
      after: `P${payload.priority ?? 3}`,
    });
    rows.push({
      label: "预计耗时",
      before: "未设置",
      after: payload.estimated_minutes ? `${payload.estimated_minutes} 分钟` : "未设置",
    });
    return rows;
  }

  if (proposal.proposal_type === "schedule_change") {
    const payload = proposal.payload as ScheduleChangePayload;
    if (payload.action === "reschedule") {
      return [
        {label: "计划日期", before: "当前安排", after: payload.scheduled_date ?? "保持不变"},
        {label: "开始时间", before: "当前安排", after: formatDateTime(payload.starts_at)},
        {label: "结束时间", before: "当前安排", after: formatDateTime(payload.ends_at)},
      ];
    }
    if (payload.action === "change_duration") {
      return [
        {
          label: "计划时长",
          before: "当前安排",
          after: payload.planned_minutes ? `${payload.planned_minutes} 分钟` : "保持不变",
        },
      ];
    }
    return [{label: "学习安排", before: "当前安排", after: "取消该安排"}];
  }

  const payload = proposal.payload as unknown as Record<string, unknown>;
  return Object.entries(payload).map(([key, value]) => ({
    label: key,
    before: "—",
    after: formatValue(value),
  }));
});

const note = computed(() => {
  if (props.proposal.proposal_type === "roadmap_change") {
    return "确认后将创建一条项目任务，不会自动排入今日计划。";
  }
  if (props.proposal.proposal_type === "schedule_change") {
    return "原安排明细未随提案携带；确认前请核对建议值。";
  }
  return "";
});
</script>

<template>
  <div class="proposal-diff">
    <table v-if="rows.length > 0">
      <thead>
        <tr><th>变更对象</th><th>原内容</th><th>修改后</th></tr>
      </thead>
      <tbody>
        <tr v-for="row in rows" :key="row.label">
          <td>{{ row.label }}</td>
          <td>{{ row.before }}</td>
          <td>{{ row.after }}</td>
        </tr>
      </tbody>
    </table>
    <p v-else class="lr-caption">该提案没有可展示的变更字段。</p>
    <p v-if="note" class="lr-caption diff-note">{{ note }}</p>
  </div>
</template>

<style scoped>
.proposal-diff table {
  width: 100%;
  border-collapse: collapse;
  font-size: var(--lr-text-sm);
}

.proposal-diff th,
.proposal-diff td {
  padding: 8px 9px;
  border-bottom: 1px solid var(--lr-border-soft);
  text-align: left;
  vertical-align: top;
}

.proposal-diff th {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
  font-weight: 500;
}

.proposal-diff td:first-child {
  color: var(--lr-ink-secondary);
  white-space: nowrap;
}

.proposal-diff td:nth-child(2) {
  color: var(--lr-ink-tertiary);
}

.proposal-diff td:nth-child(3) {
  color: var(--lr-ink);
  font-weight: 500;
  word-break: break-word;
}

.diff-note {
  margin: 8px 0 0;
}
</style>
