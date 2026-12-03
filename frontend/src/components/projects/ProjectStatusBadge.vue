<script setup lang="ts">
import type {ProjectStatus} from "../../api/projects";
import {PROJECT_STATUS_LABELS} from "../../views/projects/project-rules";
import StatusPill from "../ui/StatusPill.vue";

defineProps<{ status: ProjectStatus }>();

const STATUS_TONES = {
  draft: "neutral",
  active: "primary",
  paused: "warning",
  completed: "success",
  archived: "neutral",
} as const;
</script>

<template>
  <StatusPill :label="PROJECT_STATUS_LABELS[status]" :tone="STATUS_TONES[status]"/>
</template>
