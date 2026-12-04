<script setup lang="ts">
import {computed, nextTick, onMounted, ref} from "vue";
import {useRoute} from "vue-router";
import {
  createConversation,
  deleteConversation,
  fetchConversations,
  fetchMessages,
  streamMessage,
  type AiConversationItem,
  type AiMessageItem,
} from "../../api/aiChat";
import {describeError} from "../../api/http";
import LrButton from "../components/LrButton.vue";
import LrCard from "../components/LrCard.vue";
import LrEmptyState from "../components/LrEmptyState.vue";
import LrErrorState from "../components/LrErrorState.vue";
import LrPageHeader from "../components/LrPageHeader.vue";

const route = useRoute();
const projectId = computed(() =>
  typeof route.query.project_id === "string" ? route.query.project_id : null,
);

const conversations = ref<AiConversationItem[]>([]);
const activeId = ref("");
const messages = ref<AiMessageItem[]>([]);
const draft = ref("");
const loading = ref(true);
const messagesLoading = ref(false);
const sending = ref(false);
const error = ref("");
const messagesRef = ref<HTMLElement | null>(null);

async function loadConversations(): Promise<void> {
  loading.value = true;
  error.value = "";
  try {
    const data = await fetchConversations();
    conversations.value = data.items;
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    loading.value = false;
  }
}

async function scrollToBottom(): Promise<void> {
  await nextTick();
  const element = messagesRef.value;
  if (element) element.scrollTop = element.scrollHeight;
}

async function selectConversation(id: string): Promise<void> {
  if (activeId.value === id && messages.value.length > 0) return;
  activeId.value = id;
  messagesLoading.value = true;
  error.value = "";
  try {
    const data = await fetchMessages(id);
    messages.value = data.items;
    await scrollToBottom();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  } finally {
    messagesLoading.value = false;
  }
}

function startNew(): void {
  activeId.value = "";
  messages.value = [];
  draft.value = "";
  error.value = "";
}

async function send(): Promise<void> {
  const content = draft.value.trim();
  if (!content || sending.value) return;

  sending.value = true;
  error.value = "";
  let conversationId = activeId.value;
  try {
    if (!conversationId) {
      const conversation = await createConversation(
        projectId.value ? {project_id: projectId.value} : {},
      );
      conversationId = conversation.id;
      activeId.value = conversationId;
      conversations.value = [conversation, ...conversations.value];
    }

    const now = new Date().toISOString();
    const userMessage: AiMessageItem = {
      id: `temp-user-${Date.now()}`,
      conversation_id: conversationId,
      role: "user",
      content,
      created_at: now,
    };
    const assistantId = `temp-assistant-${Date.now()}`;
    const assistantMessage: AiMessageItem = {
      id: assistantId,
      conversation_id: conversationId,
      role: "assistant",
      content: "",
      created_at: now,
    };
    messages.value = [...messages.value, userMessage, assistantMessage];
    draft.value = "";
    await scrollToBottom();

    await streamMessage(conversationId, content, {
      onDelta: (delta) => {
        messages.value = messages.value.map((message) =>
          message.id === assistantId
            ? {...message, content: message.content + delta}
            : message,
        );
        void scrollToBottom();
      },
      onDone: (result) => {
        if (result.conversation_title) {
          conversations.value = conversations.value.map((item) =>
            item.id === conversationId
              ? {...item, title: result.conversation_title}
              : item,
          );
        }
      },
      onError: (message) => {
        error.value = message;
      },
    });

    // 流结束后重新拉取，换取真实消息 ID 与持久化内容
    const data = await fetchMessages(conversationId);
    messages.value = data.items;
    await scrollToBottom();
  } catch (cause: unknown) {
    error.value = describeError(cause);
    // 失败时用户消息已落库，重新拉取以反映真实状态，避免重复发送
    if (conversationId) {
      try {
        const data = await fetchMessages(conversationId);
        messages.value = data.items;
      } catch {
        // 保留原错误提示
      }
    }
  } finally {
    sending.value = false;
  }
}

async function removeConversation(id: string): Promise<void> {
  error.value = "";
  try {
    await deleteConversation(id);
    conversations.value = conversations.value.filter((item) => item.id !== id);
    if (activeId.value === id) startNew();
  } catch (cause: unknown) {
    error.value = describeError(cause);
  }
}

onMounted(loadConversations);
</script>

<template>
  <div class="lr-page">
    <LrPageHeader
      eyebrow="AI"
      title="AI 助手"
      description="用自然语言询问学习情况、规划任务。当前版本只做对话与建议，不直接修改任何业务数据。"
    />

    <LrErrorState v-if="error && conversations.length === 0" :message="error" @retry="loadConversations"/>

    <div class="assistant-layout">
      <LrCard padding="lg">
        <div class="section-title-row">
          <h2>对话</h2>
          <LrButton size="sm" @click="startNew">新对话</LrButton>
        </div>
        <p v-if="loading" class="lr-caption">正在读取对话…</p>
        <ul v-else-if="conversations.length > 0" class="conv-list">
          <li v-for="conversation in conversations" :key="conversation.id">
            <button
              type="button"
              :class="['conv-item', {'is-active': conversation.id === activeId}]"
              @click="selectConversation(conversation.id)"
            >
              <span class="conv-title">{{ conversation.title }}</span>
              <span class="conv-meta">{{ conversation.last_message_at ? conversation.last_message_at.slice(0, 10) : "新对话" }}</span>
            </button>
            <button class="conv-delete" type="button" aria-label="删除对话" @click.stop="removeConversation(conversation.id)">×</button>
          </li>
        </ul>
        <LrEmptyState v-else title="还没有对话" description="点击「新对话」开始。" compact/>
      </LrCard>

      <LrCard padding="lg" class="chat-card">
        <div ref="messagesRef" class="messages">
          <p v-if="messagesLoading" class="lr-caption">正在读取消息…</p>
          <LrEmptyState
            v-else-if="messages.length === 0"
            title="和 AI 助手聊聊"
            description="例如：帮我总结这周的学习情况，或为今天安排复习。"
          />
          <div
            v-for="message in messages"
            :key="message.id"
            :class="['bubble', `bubble--${message.role}`]"
          >
            {{ message.content }}
          </div>
          <p v-if="sending" class="lr-caption thinking">AI 正在思考…</p>
        </div>

        <p v-if="error && conversations.length > 0" class="chat-error" role="alert">{{ error }}</p>

        <div class="composer">
          <textarea
            v-model="draft"
            placeholder="输入问题，Enter 发送，Shift+Enter 换行"
            :disabled="sending"
            @keydown.enter.exact.prevent="send"
          />
          <LrButton variant="primary" :loading="sending" :disabled="!draft.trim()" @click="send">发送</LrButton>
        </div>
      </LrCard>
    </div>
  </div>
</template>

<style scoped>
.assistant-layout {
  display: grid;
  align-items: start;
  gap: 16px;
  grid-template-columns: minmax(220px, 260px) minmax(0, 1fr);
}

.section-title-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.section-title-row h2 {
  margin: 0;
  color: var(--lr-ink);
  font-size: var(--lr-text-base);
  font-weight: 700;
}

.conv-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 0;
  margin: 12px 0 0;
  list-style: none;
}

.conv-list li {
  display: flex;
  align-items: center;
  gap: 2px;
}

.conv-item {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  gap: 1px;
  padding: 8px 9px;
  border: 0;
  border-radius: var(--lr-radius-sm);
  background: transparent;
  text-align: left;
  cursor: pointer;
}

.conv-item:hover {
  background: var(--lr-surface-muted);
}

.conv-item.is-active {
  background: var(--lr-brand-soft);
}

.conv-title {
  overflow: hidden;
  color: var(--lr-ink);
  font-size: var(--lr-text-sm);
  text-overflow: ellipsis;
  white-space: nowrap;
}

.conv-meta {
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-xs);
}

.conv-delete {
  flex-shrink: 0;
  width: 22px;
  height: 22px;
  border: 0;
  border-radius: 5px;
  background: transparent;
  color: var(--lr-ink-tertiary);
  font-size: var(--lr-text-base);
  line-height: 1;
  cursor: pointer;
}

.conv-delete:hover {
  background: var(--lr-surface-muted);
  color: var(--lr-danger);
}

.chat-card {
  display: flex;
  min-height: 560px;
  flex-direction: column;
}

.messages {
  display: flex;
  min-height: 0;
  flex: 1;
  flex-direction: column;
  gap: 12px;
  overflow-y: auto;
  padding: 4px 0 12px;
}

.bubble {
  max-width: 78%;
  padding: 10px 12px;
  border-radius: 12px;
  font-size: var(--lr-text-sm);
  line-height: 1.65;
  white-space: pre-wrap;
  word-break: break-word;
}

.bubble--user {
  align-self: flex-end;
  background: var(--lr-brand);
  color: var(--lr-on-accent);
}

.bubble--assistant {
  align-self: flex-start;
  background: var(--lr-surface-muted);
  color: var(--lr-ink);
}

.thinking {
  margin: 0;
}

.chat-error {
  margin: 0 0 8px;
  color: var(--lr-danger);
  font-size: var(--lr-text-xs);
}

.composer {
  display: flex;
  align-items: flex-end;
  gap: 8px;
  padding-top: 12px;
  border-top: 1px solid var(--lr-border-soft);
}

.composer textarea {
  min-height: 44px;
  max-height: 140px;
  flex: 1;
  padding: 9px 11px;
  border: 1px solid var(--lr-border);
  border-radius: var(--lr-radius-sm);
  background: var(--lr-surface);
  color: var(--lr-ink);
  font-family: inherit;
  font-size: var(--lr-text-base);
  resize: vertical;
}

.composer textarea:focus {
  border-color: var(--lr-brand);
  outline: none;
  box-shadow: 0 0 0 3px var(--lr-focus);
}

@media (max-width: 900px) {
  .assistant-layout {
    grid-template-columns: 1fr;
  }

  .chat-card {
    min-height: 60vh;
  }
}
</style>
