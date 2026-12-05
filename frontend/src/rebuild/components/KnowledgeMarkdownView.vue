<script setup lang="ts">
import {computed} from "vue";
import {renderMarkdown} from "../markdown";

const props = defineProps<{
  source: string;
  format: "markdown" | "plain_text";
}>();

const html = computed(() => (props.format === "markdown" ? renderMarkdown(props.source) : ""));
</script>

<template>
  <div v-if="format === 'markdown'" class="markdown-body" v-html="html"/>
  <pre v-else class="plain-body">{{ source }}</pre>
</template>

<style scoped>
.markdown-body {
  color: var(--lr-ink);
  font-size: inherit;
  line-height: 1.85;
}

.markdown-body :deep(h1),
.markdown-body :deep(h2),
.markdown-body :deep(h3),
.markdown-body :deep(h4) {
  margin: 1.4em 0 0.55em;
  color: var(--lr-ink);
  font-family: var(--lr-font-display);
  font-weight: 800;
  line-height: 1.35;
}

.markdown-body :deep(h1) {
  font-size: 1.8em;
}

.markdown-body :deep(h2) {
  padding-bottom: 0.25em;
  border-bottom: 1px solid var(--lr-border-soft);
  font-size: 1.45em;
}

.markdown-body :deep(h3) {
  font-size: 1.2em;
}

.markdown-body :deep(h4) {
  font-size: 1.05em;
}

.markdown-body :deep(p) {
  margin: 0.8em 0;
}

.markdown-body :deep(ul),
.markdown-body :deep(ol) {
  margin: 0.7em 0;
  padding-left: 1.6em;
}

.markdown-body :deep(li) {
  margin: 0.28em 0;
}

.markdown-body :deep(blockquote) {
  margin: 1em 0;
  padding: 10px 14px;
  border-left: 3px solid var(--lr-brand);
  border-radius: 0 var(--lr-radius-sm) var(--lr-radius-sm) 0;
  background: var(--lr-brand-soft);
  color: var(--lr-ink-secondary);
}

.markdown-body :deep(blockquote p) {
  margin: 0;
}

.markdown-body :deep(pre.md-code) {
  overflow-x: auto;
  margin: 1em 0;
  padding: 14px 16px;
  border-radius: var(--lr-radius-sm);
  background: #1e2a26;
  color: #e8f5ef;
  font-size: 0.92em;
  line-height: 1.65;
}

.markdown-body :deep(code) {
  padding: 1px 5px;
  border-radius: 4px;
  background: var(--lr-surface-muted);
  color: var(--lr-brand-strong);
  font-family: "DM Sans", "Noto Sans SC", monospace;
  font-size: 0.92em;
}

.markdown-body :deep(pre.md-code code) {
  padding: 0;
  background: transparent;
  color: inherit;
}

.markdown-body :deep(a) {
  color: var(--lr-brand-strong);
  text-decoration: underline;
  text-underline-offset: 2px;
}

.markdown-body :deep(img) {
  max-width: 100%;
  border-radius: var(--lr-radius-sm);
}

.markdown-body :deep(hr) {
  margin: 1.4em 0;
  border: 0;
  border-top: 1px solid var(--lr-border-soft);
}

.plain-body {
  margin: 0;
  color: var(--lr-ink);
  font-family: inherit;
  font-size: inherit;
  line-height: 1.85;
  white-space: pre-wrap;
  word-break: break-word;
}
</style>