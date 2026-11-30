import {describe, expect, it} from "vitest";
import type {ProposalItem, RoadmapChangePayload, ScheduleChangePayload} from "../src/api/proposals.ts";
import {
  canDecide,
  payloadDetail,
  proposalStatusLabel,
  proposalSummary,
  proposalTypeLabel,
} from "../src/views/proposal/proposal-rules.ts";

function scheduleItem(patch: Partial<ProposalItem> = {}): ProposalItem {
  return {
    id: "p-1",
    proposal_type: "schedule_change",
    target_type: "scheduled_activity",
    target_id: "a-1",
    payload: {
      action: "reschedule",
      scheduled_activity_id: "a-1",
      scheduled_date: "2026-12-02",
      starts_at: null,
      ends_at: null,
      planned_minutes: 60,
    } as ScheduleChangePayload,
    reason: "与练习冲突",
    status: "pending",
    is_expired: false,
    created_at: "2026-11-30T10:00:00Z",
    reviewed_at: null,
    applied_at: null,
    ...patch,
  };
}

function roadmapItem(): ProposalItem {
  return {
    ...scheduleItem(),
    id: "p-2",
    proposal_type: "roadmap_change",
    target_type: "learning_task",
    target_id: null,
    payload: {
      action: "create_task",
      project_id: "proj-1",
      title: "完成第二章练习",
      description: null,
      stage_id: null,
      priority: 2,
      estimated_minutes: 90,
    } as RoadmapChangePayload,
  };
}

describe("AI 提案前端规则", () => {
  it("过期提案优先显示已过期", () => {
    expect(proposalStatusLabel(scheduleItem({is_expired: true}))).toBe("已过期");
    expect(proposalStatusLabel(scheduleItem({status: "applied"}))).toBe("已应用");
  });

  it("只有待处理且未过期才可决策", () => {
    expect(canDecide(scheduleItem())).toBe(true);
    expect(canDecide(scheduleItem({is_expired: true}))).toBe(false);
    expect(canDecide(scheduleItem({status: "applied"}))).toBe(false);
  });

  it("摘要与详情覆盖两类提案", () => {
    const schedule = scheduleItem();
    expect(proposalTypeLabel(schedule)).toBe("计划调整");
    expect(proposalSummary(schedule)).toContain("改期");
    expect(payloadDetail(schedule).join(" ")).toContain("60 分钟");

    const roadmap = roadmapItem();
    expect(proposalSummary(roadmap)).toContain("完成第二章练习");
    expect(payloadDetail(roadmap).join(" ")).toContain("预计 90 分钟");
  });
});
