<script setup lang="ts">
import {PROJECT_SETUP_STEPS, type ProjectSetupStage} from "../../types/project-setup";

const props = defineProps<{
  current: ProjectSetupStage;
  completed: string[];
  skipped: string[];
}>();

function stateOf(stepId: string): "done" | "current" | "skipped" | "todo" {
  if (props.completed.includes(stepId)) return "done";
  if (props.current === stepId) return "current";
  if (props.skipped.includes(stepId)) return "skipped";
  return "todo";
}
</script>

<template>
  <nav class="setup-stepper" aria-label="项目初始化步骤">
    <div
      v-for="(step, index) in PROJECT_SETUP_STEPS"
      :key="step.id"
      :class="['setup-stepper__item', `is-${stateOf(step.id)}`]"
      :aria-current="current === step.id ? 'step' : undefined"
    >
      <span class="setup-stepper__index">
        <template v-if="stateOf(step.id) === 'done'">✓</template>
        <template v-else>{{ index + 1 }}</template>
      </span>
      <span class="setup-stepper__label">{{ step.label }}</span>
      <span v-if="index < PROJECT_SETUP_STEPS.length - 1" class="setup-stepper__line" aria-hidden="true"/>
    </div>
  </nav>
</template>

<style scoped>
.setup-stepper {
  display: flex;
  overflow-x: auto;
  gap: 0;
  padding: 14px 18px;
  border: 1px solid var(--lr-border-soft);
  border-radius: var(--lr-radius-md);
  background: var(--lr-surface);
  box-shadow: var(--lr-shadow-sm);
}

.setup-stepper__item {
  display: flex;
  min-width: 0;
  flex: 1;
  align-items: center;
  gap: 8px;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-sm);
  white-space: nowrap;
}

.setup-stepper__index {
  display: inline-flex;
  width: 26px;
  height: 26px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--lr-border);
  border-radius: 50%;
  background: var(--lr-surface);
  font-weight: 700;
}

.setup-stepper__label {
  overflow: hidden;
  text-overflow: ellipsis;
}

.setup-stepper__line {
  height: 1px;
  flex: 1;
  margin: 0 10px;
  background: var(--lr-border-soft);
}

.setup-stepper__item.is-current {
  color: var(--lr-brand-strong);
  font-weight: 700;
}

.setup-stepper__item.is-current .setup-stepper__index {
  border-color: var(--lr-brand);
  background: var(--lr-brand-soft);
}

.setup-stepper__item.is-done {
  color: var(--lr-ink-secondary);
}

.setup-stepper__item.is-done .setup-stepper__index {
  border-color: var(--lr-brand);
  background: var(--lr-brand);
  color: var(--lr-on-accent);
}

.setup-stepper__item.is-skipped .setup-stepper__index {
  border-style: dashed;
}

@media (max-width: 760px) {
  .setup-stepper {
    padding: 12px 14px;
  }

  .setup-stepper__item {
    flex: 0 0 auto;
  }

  .setup-stepper__line {
    width: 24px;
    flex: 0 0 24px;
  }
}
</style>