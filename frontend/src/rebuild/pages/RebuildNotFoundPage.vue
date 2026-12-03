<script setup lang="ts">
import {RouterLink} from "vue-router";
import LrEmptyState from "../components/LrEmptyState.vue";

</script>

<template>
  <div class="lr-root not-found">
    <LrEmptyState title="页面不存在" description="这个地址没有对应页面。">
      <template #actions>
        <RouterLink class="lr-link" to="/dashboard">返回工作台</RouterLink>
      </template>
    </LrEmptyState>
  </div>
</template>

<style scoped>
.not-found {
  display: flex;
  min-height: 100vh;
  align-items: center;
  justify-content: center;
  padding: 24px;
}
</style>
