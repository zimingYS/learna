<script setup lang="ts">
import {confirmState, settleConfirm} from "../../lib/confirm";
import ConfirmDialog from "./ConfirmDialog.vue";

function confirm(): void {
  settleConfirm(true);
}

function cancel(): void {
  settleConfirm(false);
}
</script>

<template>
  <ConfirmDialog
    :open="confirmState.open"
    :title="confirmState.title"
    :message="confirmState.message"
    :confirm-label="confirmState.confirmLabel"
    :cancel-label="confirmState.cancelLabel"
    :tone="confirmState.tone"
    @confirm="confirm"
    @cancel="cancel"
  />
</template>
