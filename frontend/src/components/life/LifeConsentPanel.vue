<script setup lang="ts">
import {onMounted, ref} from "vue";
import {
  fetchLifeConsents,
  upsertLifeConsent,
  type ConsentCategory,
  type LifeConsentItem,
} from "../../api/life";
import {describeError} from "../../api/http";
import {
  CONSENT_HINTS,
  CONSENT_LABELS,
  formatDateTime,
} from "../../views/life/life-rules";

const items = ref<LifeConsentItem[]>([]);
const purposes = ref<Record<string, string>>({});
const loading = ref(false);
const saving = ref<ConsentCategory | null>(null);
const error = ref("");

onMounted(load);

async function load(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const data = await fetchLifeConsents();
    items.value = data.items;
    purposes.value = Object.fromEntries(
      data.items.map((item) => [item.category, item.purpose ?? ""]),
    );
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    loading.value = false;
  }
}

async function toggle(item: LifeConsentItem): Promise<void> {
  error.value = "";
  const granted = !item.granted;
  const purpose = (purposes.value[item.category] ?? "").trim();
  if (granted && purpose === "") {
    error.value = "授权必须填写用途（purpose）";
    return;
  }

  saving.value = item.category;
  try {
    const updated = await upsertLifeConsent(item.category, {
      granted,
      purpose: granted ? purpose : undefined,
    });
    items.value = items.value.map((current) =>
      current.category === updated.category ? updated : current,
    );
  } catch (err: unknown) {
    error.value = describeError(err);
  } finally {
    saving.value = null;
  }
}
</script>

<template>
  <section class="panel">
    <header class="panel-head">
      <div>
        <h2>AI 数据授权</h2>
        <p>默认拒绝；总开关与类别同时授权后，AI 才能读取该类数据。撤销不会删除记录。</p>
      </div>
    </header>

    <p v-if="error" class="error-banner" role="alert">{{ error }}</p>
    <p v-if="loading" class="panel-state">加载中…</p>

    <ul v-else class="consent-list">
      <li v-for="item in items" :key="item.category" class="consent-row">
        <div class="consent-info">
          <div class="consent-top">
            <span class="consent-name">{{ CONSENT_LABELS[item.category] }}</span>
            <span class="consent-badge" :class="{'consent-badge--on': item.granted}">
              {{ item.granted ? "已授权" : "未授权" }}
            </span>
          </div>
          <p class="consent-hint">{{ CONSENT_HINTS[item.category] }}</p>
          <p v-if="item.granted_at" class="consent-time">
            授权于 {{ formatDateTime(item.granted_at) }}
          </p>
        </div>

        <div class="consent-control">
          <input
            v-model="purposes[item.category]"
            class="pf-input purpose-input"
            maxlength="500"
            placeholder="用途，例如：生成作息建议"
            :disabled="item.granted || saving === item.category"
          >
          <button
            class="pf-btn"
            :class="item.granted ? 'pf-btn--ghost' : 'pf-btn--primary'"
            type="button"
            :disabled="saving === item.category"
            @click="toggle(item)"
          >
            {{ saving === item.category ? "处理中…" : item.granted ? "撤销" : "授权" }}
          </button>
        </div>
      </li>
    </ul>
  </section>
</template>

<style scoped>
.panel {
  overflow: hidden;
  border: 1px solid var(--line);
  border-radius: var(--radius-lg);
  background: var(--surface);
}

.panel-head {
  padding: 18px 20px;
  border-bottom: 1px solid var(--line);
}

.panel-head h2 {
  margin: 0;
  color: var(--ink-1);
  font-size: 16px;
  font-weight: 650;
}

.panel-head p {
  margin: 5px 0 0;
  color: var(--ink-3);
  font-size: 12.5px;
  line-height: 1.65;
}

.error-banner {
  margin: 12px 20px 0;
  padding: 8px 10px;
  border: 1px solid var(--rose-line-soft);
  border-radius: var(--radius-sm);
  background: var(--rose-soft);
  color: var(--rose-ink);
  font-size: 12.5px;
}

.panel-state {
  margin: 0;
  padding: 26px 20px;
  color: var(--ink-3);
  font-size: 13px;
  text-align: center;
}

.consent-list {
  display: flex;
  flex-direction: column;
  margin: 0;
  padding: 12px;
  gap: 8px;
  list-style: none;
}

.consent-row {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  justify-content: space-between;
  gap: 14px;
  padding: 14px;
  border: 1px solid var(--line);
  border-radius: var(--radius-md);
  background: var(--surface-muted);
}

.consent-info {
  min-width: 0;
  flex: 1;
}

.consent-top {
  display: flex;
  align-items: center;
  gap: 8px;
}

.consent-name {
  color: var(--ink-1);
  font-size: 13.5px;
  font-weight: 650;
}

.consent-badge {
  padding: 2px 7px;
  border-radius: var(--radius-pill);
  background: var(--surface);
  color: var(--ink-4);
  font-size: 10.5px;
}

.consent-badge--on {
  background: #e6f5ee;
  color: var(--success-ink);
}

.consent-hint {
  margin: 5px 0 0;
  color: var(--ink-3);
  font-size: 12px;
  line-height: 1.6;
}

.consent-time {
  margin: 4px 0 0;
  color: var(--ink-4);
  font-size: 11px;
}

.consent-control {
  display: flex;
  align-items: center;
  gap: 8px;
}

.purpose-input {
  width: 240px;
}

@media (max-width: 760px) {
  .purpose-input {
    width: 100%;
  }

  .consent-control {
    width: 100%;
  }
}
</style>
