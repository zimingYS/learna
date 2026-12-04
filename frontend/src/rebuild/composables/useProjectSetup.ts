import {computed, ref} from "vue";
import {useRoute, useRouter} from "vue-router";

import {
  fetchProjectSetupProgress,
  saveProjectSetupProgress,
} from "../../api/setupProgress";
import {
  PROJECT_SETUP_STEPS,
  isProjectSetupStep,
  projectSetupStorageKey,
  setupStepIndex,
  type ProjectSetupProgress,
  type ProjectSetupStage,
  type ProjectSetupStep,
} from "../types/project-setup";

function defaultProgress(projectId: string): ProjectSetupProgress {
  return {
    projectId,
    currentStep: "outcome",
    completedSteps: [],
    skippedSteps: [],
    draftUpdatedAt: new Date().toISOString(),
  };
}

function readProgress(projectId: string): ProjectSetupProgress {
  try {
    const raw = localStorage.getItem(projectSetupStorageKey(projectId));
    if (!raw) return defaultProgress(projectId);
    const parsed = JSON.parse(raw) as Partial<ProjectSetupProgress>;
    if (parsed.projectId !== projectId) return defaultProgress(projectId);
    return {
      projectId,
      currentStep: isProjectSetupStep(parsed.currentStep) || parsed.currentStep === "completed"
        ? parsed.currentStep
        : "outcome",
      completedSteps: Array.isArray(parsed.completedSteps)
        ? parsed.completedSteps.filter(isProjectSetupStep)
        : [],
      skippedSteps: Array.isArray(parsed.skippedSteps)
        ? parsed.skippedSteps.filter(isProjectSetupStep)
        : [],
      draftUpdatedAt: parsed.draftUpdatedAt ?? new Date().toISOString(),
    };
  } catch {
    return defaultProgress(projectId);
  }
}

export function useProjectSetup(projectId: string) {
  const route = useRoute();
  const router = useRouter();
  const progress = ref<ProjectSetupProgress>(readProgress(projectId));
  const loaded = ref(false);

  function saveRemote(): void {
    void saveProjectSetupProgress(projectId, {
      current_step: progress.value.currentStep,
      completed_steps: progress.value.completedSteps,
      skipped_steps: progress.value.skippedSteps,
    }).catch(() => {
      // 本地缓存仍保留；下一次步骤变化会重试
    });
  }

  function persist(): void {
    progress.value.draftUpdatedAt = new Date().toISOString();
    localStorage.setItem(
      projectSetupStorageKey(projectId),
      JSON.stringify(progress.value),
    );
    saveRemote();
  }

  async function load(): Promise<void> {
    try {
      const remote = await fetchProjectSetupProgress(projectId);
      if (remote.updated_at) {
        progress.value = {
          projectId,
          currentStep: remote.current_step,
          completedSteps: remote.completed_steps.filter(isProjectSetupStep),
          skippedSteps: remote.skipped_steps.filter(isProjectSetupStep),
          draftUpdatedAt: remote.updated_at,
        };
        localStorage.setItem(
          projectSetupStorageKey(projectId),
          JSON.stringify(progress.value),
        );
      } else {
        saveRemote();
      }
    } catch {
      // 网络失败时保留本地缓存，页面仍可继续
    } finally {
      loaded.value = true;
    }
  }

  function firstIncomplete(): ProjectSetupStage {
    const done = new Set(progress.value.completedSteps);
    const skipped = new Set(progress.value.skippedSteps);
    const next = PROJECT_SETUP_STEPS.find(
      (step) => !done.has(step.id) && !skipped.has(step.id),
    );
    return next?.id ?? "completed";
  }

  const currentStep = computed<ProjectSetupStage>(() => {
    const queryStep = route.query.step;
    if (isProjectSetupStep(queryStep) || queryStep === "completed") {
      return queryStep;
    }
    return firstIncomplete();
  });

  const stepIndex = computed(() => setupStepIndex(currentStep.value));

  const currentMeta = computed(() => {
    if (currentStep.value === "completed") return null;
    return PROJECT_SETUP_STEPS.find((step) => step.id === currentStep.value) ?? null;
  });

  function goStep(step: ProjectSetupStage): void {
    progress.value.currentStep = step;
    persist();
    const query = step === "planning" ? {...route.query, step} : {step};
    void router.replace({query});
  }

  function markCompleted(step: ProjectSetupStep): void {
    if (!progress.value.completedSteps.includes(step)) {
      progress.value.completedSteps.push(step);
    }
    progress.value.skippedSteps = progress.value.skippedSteps.filter((item) => item !== step);
    persist();
    goStep(firstIncomplete());
  }

  function markSkipped(step: ProjectSetupStep): void {
    if (!progress.value.skippedSteps.includes(step)) {
      progress.value.skippedSteps.push(step);
    }
    progress.value.completedSteps = progress.value.completedSteps.filter((item) => item !== step);
    persist();
    goStep(firstIncomplete());
  }

  function goBack(): void {
    const previous = PROJECT_SETUP_STEPS[Math.max(0, stepIndex.value - 1)];
    if (previous) goStep(previous.id);
  }

  function isDone(step: ProjectSetupStep): boolean {
    return progress.value.completedSteps.includes(step);
  }

  function isSkipped(step: ProjectSetupStep): boolean {
    return progress.value.skippedSteps.includes(step);
  }

  function clear(): void {
    progress.value.currentStep = "completed";
    persist();
    localStorage.removeItem(projectSetupStorageKey(projectId));
  }

  return {
    progress,
    loaded,
    load,
    currentStep,
    stepIndex,
    currentMeta,
    goStep,
    goBack,
    markCompleted,
    markSkipped,
    isDone,
    isSkipped,
    clear,
  };
}