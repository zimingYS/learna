<script setup lang="ts">
import {RouterLink} from "vue-router";
defineProps<{projectId: string}>();
</script>

<template>
  <nav class="mastery-review-nav" aria-label="掌握与复习子导航">
    <RouterLink :to="`/projects/${projectId}/mastery`" active-class="is-active">掌握度</RouterLink>
    <RouterLink :to="`/projects/${projectId}/reviews`" active-class="is-active">复习队列</RouterLink>
  </nav>
</template>

<style scoped>
.mastery-review-nav { display: inline-flex; align-self: flex-start; gap: 4px; padding: 4px; border: 1px solid var(--lr-border-soft); border-radius: 999px; background: var(--lr-surface); }
.mastery-review-nav a { padding: 5px 12px; border-radius: 999px; color: var(--lr-ink-secondary); font-size: var(--lr-text-xs); text-decoration: none; }
.mastery-review-nav a.is-active { background: var(--lr-brand-soft); color: var(--lr-brand-strong); font-weight: 700; }
</style>
