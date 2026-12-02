<script setup lang="ts">
import {computed, onBeforeUnmount, onMounted, ref, watch} from "vue";
import {useRouter} from "vue-router";
import {fetchContents, type ContentItem} from "../../api/contents";
import {describeError} from "../../api/http";
import {fetchProjects, type ProjectItem} from "../../api/projects";
import {fetchQuestions, type QuestionSummary} from "../../api/question";

const router = useRouter();

const rootRef = ref<HTMLElement | null>(null);
const inputRef = ref<HTMLInputElement | null>(null);
const keyword = ref("");
const open = ref(false);
const loading = ref(false);
const searched = ref(false);
const error = ref("");

const contents = ref<ContentItem[]>([]);
const projects = ref<ProjectItem[]>([]);
const questions = ref<QuestionSummary[]>([]);

const hasResults = computed(
  () => projects.value.length > 0 || contents.value.length > 0 || questions.value.length > 0,
);

let debounce: ReturnType<typeof setTimeout> | undefined;

watch(keyword, (raw) => {
  if (debounce !== undefined) {
    clearTimeout(debounce);
  }

  const term = raw.trim();
  if (term === "") {
    contents.value = [];
    projects.value = [];
    questions.value = [];
    searched.value = false;
    open.value = false;
    return;
  }

  open.value = true;
  debounce = setTimeout(() => {
    void search(term);
  }, 250);
});

async function search(term: string): Promise<void> {
  loading.value = true;
  error.value = "";

  const results = await Promise.allSettled([
    fetchContents({q: term, page_size: 5, status: "active"}),
    fetchQuestions({keyword: term, page_size: 5}),
    fetchProjects({page_size: 100}),
  ]);

  const [contentResult, questionResult, projectResult] = results;

  if (contentResult.status === "fulfilled") {
    contents.value = contentResult.value.items;
  } else {
    contents.value = [];
  }

  if (questionResult.status === "fulfilled") {
    questions.value = questionResult.value.items;
  } else {
    questions.value = [];
  }

  if (projectResult.status === "fulfilled") {
    const lowered = term.toLowerCase();
    projects.value = projectResult.value.items
      .filter((item) => item.name.toLowerCase().includes(lowered))
      .slice(0, 5);
  } else {
    projects.value = [];
  }

  searched.value = true;

  if (results.every((result) => result.status === "rejected")) {
    const failed = results[0];
    if (failed?.status === "rejected") {
      error.value = describeError(failed.reason);
    }
  }

  loading.value = false;
}

function go(path: string): void {
  open.value = false;
  keyword.value = "";
  void router.push(path);
}

function contentPath(term: string): string {
  return `/contents?q=${encodeURIComponent(term)}`;
}

function questionPath(term: string): string {
  return `/questions?q=${encodeURIComponent(term)}`;
}

function handleKeydown(event: KeyboardEvent): void {
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
    event.preventDefault();
    inputRef.value?.focus();
    open.value = true;
  }
  if (event.key === "Escape") {
    open.value = false;
  }
}

function handleClickOutside(event: MouseEvent): void {
  if (rootRef.value && !rootRef.value.contains(event.target as Node)) {
    open.value = false;
  }
}

onMounted(() => {
  window.addEventListener("keydown", handleKeydown);
  document.addEventListener("click", handleClickOutside);
});

onBeforeUnmount(() => {
  window.removeEventListener("keydown", handleKeydown);
  document.removeEventListener("click", handleClickOutside);
});
</script>

<template>
  <div ref="rootRef" class="global-search">
    <label class="search-box">
      <svg aria-hidden="true" fill="none" stroke="currentColor" stroke-linecap="round"
           stroke-linejoin="round" stroke-width="1.8" viewBox="0 0 24 24">
        <circle cx="11" cy="11" r="7"/>
        <path d="m20 20-3.5-3.5"/>
      </svg>
      <input
        ref="inputRef"
        v-model="keyword"
        aria-label="全局搜索"
        placeholder="搜索知识点、项目或题目…"
        type="search"
      >
      <kbd v-if="keyword.trim() === ''">Ctrl K</kbd>
    </label>

    <div v-if="open && keyword.trim() !== ''" class="search-pop">
      <p v-if="loading" class="search-state">搜索中…</p>
      <p v-else-if="error !== ''" class="search-state search-state--error">{{ error }}</p>
      <template v-else>
        <section v-if="projects.length > 0" class="result-group">
          <p class="result-title">学习项目</p>
          <button
            v-for="item in projects"
            :key="item.id"
            class="result-item"
            type="button"
            @click="go(`/projects/${item.id}`)"
          >
            <span class="result-label">{{ item.name }}</span>
            <span class="result-hint">项目</span>
          </button>
        </section>

        <section v-if="contents.length > 0" class="result-group">
          <p class="result-title">学习内容</p>
          <button
            v-for="item in contents"
            :key="item.id"
            class="result-item"
            type="button"
            @click="go(contentPath(keyword.trim()))"
          >
            <span class="result-label">{{ item.title }}</span>
            <span class="result-hint">内容</span>
          </button>
        </section>

        <section v-if="questions.length > 0" class="result-group">
          <p class="result-title">题库</p>
          <button
            v-for="item in questions"
            :key="item.id"
            class="result-item"
            type="button"
            @click="go(questionPath(keyword.trim()))"
          >
            <span class="result-label">{{ item.stem }}</span>
            <span class="result-hint">题目</span>
          </button>
        </section>

        <p v-if="searched && !hasResults && !loading" class="search-state">
          没有找到匹配的项目、内容或题目。
        </p>
      </template>
    </div>
  </div>
</template>

<style scoped>
.global-search {
  position: relative;
  width: min(460px, 100%);
  min-width: 0;
}

.search-box {
  display: flex;
  align-items: center;
  gap: 9px;

  min-height: var(--control-height-default);
  padding: 0 13px;

  border: 1px solid transparent;
  border-radius: var(--radius-pill);

  background: var(--surface);
  box-shadow: var(--shadow-xs);

  transition: border-color 0.18s var(--ease), box-shadow 0.18s var(--ease);
}

.search-box:focus-within {
  border-color: var(--brand);
  box-shadow: 0 0 0 3px var(--brand-ring);
}

.search-box svg {
  flex-shrink: 0;
  width: 16px;
  height: 16px;
  color: var(--ink-4);
}

.search-box input {
  min-width: 0;
  flex: 1;

  border: none;

  background: transparent;
  color: var(--ink-1);
  font-size: var(--text-body-sm);
}

.search-box input::placeholder {
  color: var(--ink-4);
}

.search-box kbd {
  flex-shrink: 0;

  padding: 2px 6px;

  border: 1px solid var(--line);
  border-radius: var(--radius-xs);

  color: var(--ink-3);
  font-size: var(--text-micro);
  font-family: inherit;
}

.search-pop {
  position: absolute;
  z-index: var(--z-popover);
  top: calc(100% + 8px);
  left: 0;

  width: 100%;
  max-height: 420px;
  overflow-y: auto;

  padding: 12px;

  border: 1px solid var(--line);
  border-radius: var(--radius-modal);

  background: var(--surface);
  box-shadow: var(--shadow-md);
}

.search-state {
  margin: 8px;
  color: var(--ink-3);
  font-size: var(--text-caption);
}

.search-state--error {
  color: var(--rose-ink);
}

.result-group + .result-group {
  margin-top: 8px;
  padding-top: 8px;
  border-top: 1px solid var(--line);
}

.result-title {
  margin: 4px 8px;
  color: var(--ink-3);
  font-size: var(--text-micro);
  font-weight: var(--weight-semibold);
  letter-spacing: 0.4px;
}

.result-item {
  display: flex;
  width: 100%;
  min-height: var(--control-height-secondary);
  align-items: center;
  gap: 8px;

  padding: 8px 9px;

  border: none;
  border-radius: var(--radius-control);

  background: transparent;
  text-align: left;
  cursor: pointer;
}

.result-item:hover {
  background: var(--brand-soft);
}

.result-label {
  overflow: hidden;

  flex: 1;

  color: var(--ink-1);
  font-size: var(--text-caption);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.result-hint {
  flex-shrink: 0;
  color: var(--ink-3);
  font-size: var(--text-micro);
}

@media (max-width: 760px) {
  .global-search {
    width: 100%;
  }

  .search-box {
    min-height: var(--control-height-touch);
  }

  .search-box kbd {
    display: none;
  }
}
</style>
