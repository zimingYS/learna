<script setup lang="ts">
import {computed} from "vue";
import {useRoute} from "vue-router";
import {useProjectContext} from "../composables/useProjectContext";
import ProjectCurrentStage from "./projects/overview/components/ProjectCurrentStage.vue";
import ProjectNextAction from "./projects/overview/components/ProjectNextAction.vue";
import ProjectProgressSummary from "./projects/overview/components/ProjectProgressSummary.vue";
import ProjectRecentActivity from "./projects/overview/components/ProjectRecentActivity.vue";
import ProjectRecentArtifacts from "./projects/overview/components/ProjectRecentArtifacts.vue";
import ProjectReviewReminder from "./projects/overview/components/ProjectReviewReminder.vue";
import ProjectTodayTasks from "./projects/overview/components/ProjectTodayTasks.vue";
import {useProjectOverview} from "./projects/overview/useProjectOverview";

const route = useRoute();
const {project} = useProjectContext();
const projectId = computed(() => String(route.params.projectId ?? ""));

const {
  loading,
  error,
  sessions,
  sessionContentTitles,
  todayActivities,
  roadmap,
  nextTask,
  nextTaskContents,
  currentStage,
  stageDone,
  stageTotal,
  weakCount,
  reviewCounts,
  metrics,
  artifacts,
  unscheduledCount,
  reload,
} = useProjectOverview(projectId.value);

const theoryEnabled = computed(() => project.value?.theory_enabled ?? true);
const practiceEnabled = computed(() => project.value?.practice_enabled ?? true);
</script>

<template>
  <main class="overview-page">
    <p v-if="error" class="error-banner" role="alert">{{ error }}</p>

    <ProjectProgressSummary
      :metrics="metrics"
      :theory-enabled="theoryEnabled"
      :loading="loading"
    />

    <ProjectCurrentStage
      :project-id="projectId"
      :roadmap="roadmap"
      :stage="currentStage"
      :stage-done="stageDone"
      :stage-total="stageTotal"
      :loading="loading"
    />

    <ProjectNextAction
      :project-id="projectId"
      :task="nextTask"
      :contents="nextTaskContents"
      :loading="loading"
      @focused="reload"
    />

    <div class="overview-bottom">
      <ProjectTodayTasks
        :project-id="projectId"
        :activities="todayActivities"
        :unscheduled-count="unscheduledCount"
        :loading="loading"
      />
      <ProjectReviewReminder
        v-if="theoryEnabled"
        :project-id="projectId"
        :due-today="reviewCounts.dueToday"
        :overdue="reviewCounts.overdue"
        :weak="weakCount"
        :loading="loading"
      />
    </div>

    <ProjectRecentActivity
      :project-id="projectId"
      :sessions="sessions"
      :content-titles="sessionContentTitles"
      :loading="loading"
    />

    <ProjectRecentArtifacts
      v-if="practiceEnabled"
      :project-id="projectId"
      :artifacts="artifacts"
      :loading="loading"
    />
  </main>
</template>

<style scoped>
.overview-page {
  display: flex;
  flex-direction: column;
  gap: 18px;

  width: 100%;
  max-width: var(--page-width-m);
  margin: 0 auto;
}

.overview-bottom {
  display: grid;
  gap: 18px;
  grid-template-columns: repeat(2, minmax(0, 1fr));
}

.error-banner {
  padding: 10px 14px;
  margin: 0;

  border: 1px solid var(--rose-line);
  border-radius: 10px;

  background: var(--rose-soft);
  color: var(--rose-ink);

  font-size: 13px;
}

@media (max-width: 900px) {
  .overview-bottom {
    grid-template-columns: 1fr;
  }
}
</style>
