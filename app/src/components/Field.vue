<script setup lang="ts">
// A labelled setting row. Shows a "?" badge when the setting isn't confirmed yet.
import { computed } from "vue";
import { isConfirmed, prefs } from "../store";
const props = defineProps<{ label: string; path?: string; value?: string | number; inline?: boolean }>();
const guessed = computed(() => !!props.path && !isConfirmed(props.path));
const locked = computed(() => guessed.value && !prefs.allowUnconfirmed);
</script>
<template>
  <div class="field" :class="{ inline, locked }">
    <div class="lab">
      <span>{{ label }}<i v-if="guessed" class="q" title="Not confirmed yet: the meaning of this setting is a best guess. Locked unless 'Allow unconfirmed settings' is on (Settings).">?</i></span>
      <b v-if="value !== undefined">{{ value }}</b>
    </div>
    <fieldset :disabled="locked"><slot /></fieldset>
  </div>
</template>
<style scoped>
.field { display: flex; flex-direction: column; gap: 6px; }
fieldset { border: 0; margin: 0; padding: 0; min-width: 0; display: contents; }
.field.locked fieldset > * { opacity: 0.45; pointer-events: none; }
.field.inline { flex-direction: row; justify-content: space-between; align-items: center; }
.lab { display: flex; justify-content: space-between; align-items: center; font-size: 13px; color: #c9ccd3; }
.lab b { color: #fff; font-weight: 600; }
.q { display: inline-grid; place-items: center; width: 15px; height: 15px; margin-left: 6px; border-radius: 50%; background: #3a3d44; color: #e9b949; font: 700 10px system-ui; font-style: normal; cursor: help; }
</style>
