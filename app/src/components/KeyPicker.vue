<script setup lang="ts">
// Pick a button / key / mouse action by name (same names as `tuxsir keys`).
import keys from "../keys.json";
defineProps<{ allowNone?: boolean }>();
const model = defineModel<string>();
const groups = ["Controller", "Keyboard", "Numpad & media", "Mouse"];
const pretty = (n: string) => n.replace(/^key_|^kp_/, (m) => (m === "kp_" ? "Num " : "")).replace(/_/g, " ").replace(/^\w/, (c) => c.toUpperCase());
</script>
<template>
  <select v-model="model" class="kp">
    <option v-if="allowNone" value="none">None</option>
    <option v-if="model === 'unset'" value="unset">(unset)</option>
    <optgroup v-for="g in groups" :key="g" :label="g">
      <option v-for="k in keys.filter((k) => k.group === g)" :key="k.name" :value="k.name">{{ pretty(k.name) }}</option>
    </optgroup>
  </select>
</template>
<style scoped>
.kp { width: 100%; }
</style>
