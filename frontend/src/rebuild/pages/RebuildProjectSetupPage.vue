<script setup lang="ts">
import {computed, onMounted, ref, watch} from "vue";
import {useRoute, useRouter} from "vue-router";

import {applyProjectAction, fetchProject, type ProjectItem} from "../../api/projects";
import ProjectSetupLayout from "../components/setup/ProjectSetupLayout.vue";
import OutcomeStep from "../components/setup/OutcomeStep.vue";
import PlanningModeStep from "../components/setup/PlanningModeStep.vue";
import StagePlanReviewStep from "../components/setup/StagePlanReviewStep.vue";
import StageGoalStep from "../components/setup/StageGoalStep.vue";
import TaskBreakdownStep from "../components/setup/TaskBreakdownStep.vue";
import FirstScheduleStep from "../components/setup/FirstScheduleStep.vue";
import ProjectSetupSummary from "../components/setup/ProjectSetupSummary.vue";
import LrCard from "../components/LrCard.vue";
import LrErrorState from "../components/LrErrorState.vue";
import {useProjectSetup} from "../composables/useProjectSetup";

const route = useRoute();
const router = useRouter();
const projectId = String(route.params.projectId);
const setup = useProjectSetup(projectId);

const project = ref<ProjectItem | null>(null);
const loading = ref(true);
const error = ref("");
const planningPhase = ref<"mode" | "review">(
  route.query.substep === "review" ? "review" : "mode",
);

const title = computed(() => {
  if (setup.currentStep.value === "completed") return "项目准备完成";
  if (setup.currentStep.value === "planning" && planningPhase.value === "review") {
    return "学习阶段规划";
  }
  return setup.currentMeta.value?.title ?? "项目初始化";
});

const description = computed(() => {
  if (setup.currentStep.value === "completed") {
    return "你的项目已经建立了基本学习规划，接下来可以开始执行。";
  }
  if (setup.currentStep.value === "planning" && planningPhase.value === "review") {
    return "检查阶段名称、顺序和时间；确认后阶段规划才正式生效。";
  }
  return setup.currentMeta.value?.description ?? "";
});

watch(
  () => route.query.substep,
  (value) => {
    planningPhase.value = value === "review" ? "review" : "mode";
  },
);

async function loadProject(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const [projectData] = await Promise.all([fetchProject(projectId), setup.load()]);
    project.value = projectData;
  } catch (cause: unknown) {
    error.value = cause instanceof Error ? cause.message : "读取项目失败";
  } finally {
    loading.value = false;
  }
}

function toReview(): void {
  planningPhase.value = "review";
  void router.replace({query: {...route.query, step: "planning", substep: "review"}});
}

function backToMode(): void {
  planningPhase.value = "mode";
  void router.replace({query: {...route.query, step: "planning", substep: "mode"}});
}

function handleNext(): void {
  const step = setup.currentStep.value;
  if (step === "completed") return;
  setup.markCompleted(step);
}

function handleSkip(): void {
  const step = setup.currentStep.value;
  if (step === "completed") return;
  setup.markSkipped(step);
}

function handleBack(): void {
  if (setup.currentStep.value === "planning" && planningPhase.value === "review") {
    backToMode();
    return;
  }
  setup.goBack();
}

async function enterProject(): Promise<void> {
  try {
    if (project.value?.status === "draft") {
      project.value = await applyProjectAction(projectId, "activate");
    }
    setup.clear();
    await router.push(`/projects/${projectId}`);
  } catch (cause: unknown) {
    error.value = cause instanceof Error ? cause.message : "进入项目工作空间失败";
  }
}

onMounted(loadProject);
</script>

<template>
  <LrCard v-if="loading" padding="lg"><p class="lr-caption">正在读取项目…</p></LrCard>
  <LrErrorState v-else-if="error && !project" :message="error" @retry="loadProject"/>
  <ProjectSetupLayout
    v-else-if="project"
    :project-id="projectId"
    :project-name="project.name"
    :title="title"
    :description="description"
    :current="setup.currentStep.value"
    :completed="setup.progress.value.completedSteps"
    :skipped="setup.progress.value.skippedSteps"
  >
    <OutcomeStep
      v-if="setup.currentStep.value === 'outcome'"
      :project-id="projectId"
      @back="handleBack"
      @skip="handleSkip"
      @next="handleNext"
    />
    <PlanningModeStep
      v-else-if="setup.currentStep.value === 'planning' && planningPhase === 'mode'"
      :project-id="projectId"
      @back="handleBack"
      @next="toReview"
    />
    <StagePlanReviewStep
      v-else-if="setup.currentStep.value === 'planning'"
      :project-id="projectId"
      @back="handleBack"
      @next="handleNext"
    />
    <StageGoalStep
      v-else-if="setup.currentStep.value === 'stage-goals'"
      :project-id="projectId"
      @back="handleBack"
      @skip="handleSkip"
      @next="handleNext"
    />
    <TaskBreakdownStep
      v-else-if="setup.currentStep.value === 'tasks'"
      :project-id="projectId"
      @back="handleBack"
      @skip="handleSkip"
      @next="handleNext"
    />
    <FirstScheduleStep
      v-else-if="setup.currentStep.value === 'first-schedule'"
      :project-id="projectId"
      @back="handleBack"
      @skip="handleSkip"
      @next="handleNext"
    />
    <ProjectSetupSummary
      v-else
      :project-id="projectId"
      @back="handleBack"
      @enter="enterProject"
    />
  </ProjectSetupLayout>
</template>