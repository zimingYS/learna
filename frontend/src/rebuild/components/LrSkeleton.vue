<script setup lang="ts">
withDefaults(
  defineProps<{
    width?: string;
    height?: number;
    radius?: string;
    circle?: boolean;
  }>(),
  {width: "100%", height: 16, radius: "8px", circle: false},
);
</script>

<template>
  <span
    :class="['lr-skeleton', {'lr-skeleton--circle': circle}]"
    :style="{width, height: `${height}px`, borderRadius: circle ? '50%' : radius}"
    aria-hidden="true"
  />
</template>

<style scoped>
.lr-skeleton {
  display: block;
  background: linear-gradient(90deg, #eeece5 25%, #f7f5ef 37%, #eeece5 63%);
  background-size: 400% 100%;
  animation: lr-skeleton-shimmer 1.4s ease infinite;
}

@keyframes lr-skeleton-shimmer {
  0% {
    background-position: 100% 50%;
  }
  100% {
    background-position: 0 50%;
  }
}
</style>
