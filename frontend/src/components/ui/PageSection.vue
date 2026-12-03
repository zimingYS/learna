<script setup lang="ts">
withDefaults(
  defineProps<{
    title: string;
    description?: string;
    plain?: boolean;
    level?: 2 | 3;
  }>(),
  {description: "", plain: false, level: 2},
);
</script>

<template>
  <section :class="['page-section', {'page-section--plain': plain}]">
    <header class="page-section__head">
      <div class="page-section__copy">
        <slot name="title">
          <component :is="`h${level}`" class="page-section__title">{{ title }}</component>
        </slot>
        <p v-if="description" class="page-section__description">{{ description }}</p>
      </div>

      <div v-if="$slots.meta || $slots.actions" class="page-section__aside">
        <slot name="meta"/>
        <slot name="actions"/>
      </div>
    </header>

    <div class="page-section__content">
      <slot/>
    </div>
  </section>
</template>

<style scoped>
.page-section {
  padding: 18px 20px;

  border: 1px solid var(--line);
  border-radius: var(--radius-card);

  background: var(--surface);
  box-shadow: var(--shadow-xs);
}

.page-section--plain {
  padding: 0;
  border: 0;
  border-radius: 0;
  background: transparent;
  box-shadow: none;
}

.page-section__head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 14px;
}

.page-section__copy {
  min-width: 0;
}

.page-section__title {
  margin: 0;

  color: var(--ink-1);
  font-size: var(--text-card-title);
  font-weight: var(--weight-semibold);
  letter-spacing: -0.2px;
}

.page-section__description {
  margin: 5px 0 0;

  color: var(--ink-4);
  font-size: var(--text-caption);
  line-height: 1.6;
}

.page-section__aside {
  display: flex;
  flex-shrink: 0;
  flex-wrap: wrap;
  align-items: center;
  justify-content: flex-end;
  gap: 10px;

  color: var(--ink-4);
  font-size: var(--text-caption);
}

.page-section__content {
  margin-top: 12px;
}

.page-section--plain .page-section__content {
  margin-top: 10px;
}

@media (max-width: 600px) {
  .page-section {
    padding: 16px;
  }

  .page-section__head {
    flex-direction: column;
    gap: 8px;
  }

  .page-section__aside {
    justify-content: flex-start;
  }
}
</style>
