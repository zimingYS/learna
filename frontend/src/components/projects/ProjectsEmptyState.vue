<script setup lang="ts">
import EmptyState from "../ui/EmptyState.vue";

defineProps<{
  // true = 有筛选条件但没结果，文案与操作都不同
  filtered: boolean;
}>();

const emit = defineEmits<{
  create: [];
  reset: [];
}>();
</script>

<template>
  <EmptyState
    :title="filtered ? '该筛选下暂无项目' : '还没有学习项目'"
    :description="filtered ? '换个状态看看，或清除筛选回到全部项目。' : '先建一个项目作为容器，之后的目标、阶段与任务都挂在它下面。'"
    icon="folder"
  >
    <template #actions>
      <button v-if="filtered" class="ghost-btn" type="button" @click="emit('reset')">清除筛选</button>
      <button v-else class="create-btn" type="button" @click="emit('create')">
        <span aria-hidden="true" class="plus-icon">+</span>
        创建第一个项目
      </button>
    </template>
  </EmptyState>
</template>

<style scoped>
.create-btn {
  display: inline-flex;
  min-height: 42px;
  align-items: center;
  gap: 8px;
  padding: 0 18px;

  border: none;
  border-radius: 9px;

  background: var(--brand);
  box-shadow: 0 3px 10px rgb(59 130 246 / 22%);
  color: #fff;

  font-size: 14px;
  font-weight: 600;
  cursor: pointer;
}

.create-btn:hover {
  background: var(--brand-strong);
}

.plus-icon {
  font-size: 20px;
  font-weight: 400;
  line-height: 1;
}

.ghost-btn {
  min-height: 38px;
  padding: 0 16px;

  border: 1px solid var(--line-strong);
  border-radius: 8px;

  background: var(--surface);
  color: var(--ink-2);

  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
}

.ghost-btn:hover {
  background: var(--surface-muted);
}
</style>
