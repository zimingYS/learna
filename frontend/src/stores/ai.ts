import {defineStore} from "pinia";
import {ref} from "vue";

import {
  createAnalysis,
  fetchAiStatus,
  type AiAnalysisResult,
  type AiAnalysisType,
  type AiStatus,
} from "../api/ai";
import {describeError} from "../api/http";
import {fetchProjects, type ProjectItem} from "../api/projects";

// 时间范围给固定档位而不是自由输入：AI 结论的可信度依赖样本量，
// 让用户随手填「3 天」再抱怨结论空泛，不如把常见窗口摆出来
export const PERIOD_OPTIONS = [7, 14, 30, 90, 180, 365] as const;

export interface AnalysisTypeOption {
  value: AiAnalysisType;
  label: string;
  hint: string;
}

export const ANALYSIS_TYPE_OPTIONS: AnalysisTypeOption[] = [
  {
    value: "session_summary",
    label: "学习记录总结",
    hint: "这段时间学了什么、投入多少、产出什么",
  },
  {
    value: "content_analysis",
    label: "学习内容分析",
    hint: "知识点的分布、推进与覆盖情况",
  },
  {
    value: "problem_analysis",
    label: "问题与困难分析",
    hint: "暴露出的卡点、停滞与阻塞",
  },
  {
    value: "achievement_summary",
    label: "学习成果总结",
    hint: "可验证的产出：时长、活动、证据",
  },
  {
    value: "next_steps",
    label: "后续学习建议",
    hint: "下一步最该推进什么",
  },
];

export const useAiStore = defineStore("ai", () => {
  const status = ref<AiStatus | null>(null);
  const statusLoading = ref(false);

  const projects = ref<ProjectItem[]>([]);

  const analysisType = ref<AiAnalysisType>("session_summary");
  const periodDays = ref(30);
  const projectId = ref("");
  const focus = ref("");

  const result = ref<AiAnalysisResult | null>(null);
  const running = ref(false);
  const error = ref("");

  // AI 能力状态：不可用时前端要明确告知原因，而不是等用户点了才报错
  async function loadStatus(): Promise<void> {
    statusLoading.value = true;

    try {
      status.value = await fetchAiStatus();
    } catch (e: unknown) {
      // 状态查询本身失败不该弹错误横幅：主流程仍可用，只是不知道能力状态
      status.value = {
        available: false,
        model: null,
        reason: describeError(e),
      };
    } finally {
      statusLoading.value = false;
    }
  }

  async function loadProjects(): Promise<void> {
    try {
      const data = await fetchProjects({
        page: 1,
        page_size: 100,
        include_archived: false,
      });

      projects.value = data.items;
    } catch {
      // 项目下拉失败不阻断分析：后端取数仍按 owner 过滤
      projects.value = [];
    }
  }

  function setType(value: AiAnalysisType): void {
    analysisType.value = value;
  }

  function setPeriod(value: number): void {
    periodDays.value = value;
  }

  function setProject(value: string): void {
    projectId.value = value;
  }

  async function run(): Promise<boolean> {
    if (running.value) {
      return false;
    }

    running.value = true;
    error.value = "";
    result.value = null;

    try {
      result.value = await createAnalysis({
        analysis_type: analysisType.value,
        period_days: periodDays.value,
        project_id: projectId.value === "" ? null : projectId.value,
        focus: focus.value.trim() === "" ? null : focus.value.trim(),
      });

      return true;
    } catch (e: unknown) {
      error.value = describeError(e);
      result.value = null;

      return false;
    } finally {
      running.value = false;
    }
  }

  function reset(): void {
    result.value = null;
    error.value = "";
  }

  return {
    status,
    statusLoading,
    projects,
    analysisType,
    periodDays,
    projectId,
    focus,
    result,
    running,
    error,
    loadStatus,
    loadProjects,
    setType,
    setPeriod,
    setProject,
    run,
    reset,
  };
});
