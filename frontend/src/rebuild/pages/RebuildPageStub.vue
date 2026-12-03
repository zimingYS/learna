<script setup lang="ts">
import {computed} from "vue";
import {useRoute} from "vue-router";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrPageHeader from "../components/LrPageHeader.vue";

const route = useRoute();
const title = computed(() => (route.meta.title as string | undefined) ?? "页面");
</script>

<template>
  <div class="lr-page">
    <LrPageHeader :title="title" description="阶段 B 已建立页面骨架。完整业务页面将在阶段 C 按顺序实现。"/>
    <LrEmptyState
      :title="`${title}将在阶段 C 实现`"
      description="本页当前只验证新应用骨架与路由；不会用静态占位数据冒充业务页面。"
    />
  </div>
</template>
