<script setup lang="ts">
defineProps<{
  title: string;
  description?: string;
}>();
</script>

<template>
  <header class="page-header">
    <div v-if="$slots.breadcrumb" class="page-header__breadcrumb">
      <slot name="breadcrumb"/>
    </div>

    <div class="page-header__main">
      <div class="page-header__copy">
        <h1>{{ title }}</h1>
        <p v-if="description" class="page-header__description">{{ description }}</p>
        <slot/>
      </div>

      <div v-if="$slots.actions" class="page-header__actions">
        <slot name="actions"/>
      </div>
    </div>
  </header>
</template>

<style scoped>
.page-header {
  display: grid;
  gap: 8px;
  margin-bottom: var(--space-6);
}

.page-header__main {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: var(--space-4);
}

.page-header__copy {
  min-width: 0;
}

.page-header__copy h1 {
  margin: 0;
  color: var(--ink-1);
  font-size: var(--text-page-title);
  font-weight: var(--weight-bold);
  letter-spacing: -0.6px;
  line-height: 1.3;
  overflow-wrap: anywhere;
}

.page-header__description {
  display: -webkit-box;
  overflow: hidden;
  max-width: var(--reading-width);
  margin: 7px 0 0;
  color: var(--ink-3);
  font-size: var(--text-body);
  line-height: 1.6;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
}

.page-header__actions {
  display: flex;
  flex-shrink: 0;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 10px;
}

@media (max-width: 760px) {
  .page-header__main {
    flex-direction: column;
  }

  .page-header__copy h1 {
    font-size: var(--text-page-title-sm);
    letter-spacing: -0.4px;
  }

  .page-header__actions {
    display: grid;
    width: 100%;
  }
}
</style>
