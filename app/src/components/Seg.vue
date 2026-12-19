<script setup lang="ts">
// Segmented choice.
defineProps<{ options: { v: string | number; label: string; disabled?: boolean }[]; small?: boolean }>();
const model = defineModel<string | number>();
</script>
<template>
  <div class="seg" :class="{ small }">
    <button v-for="o in options" :key="o.v" :class="{ on: model === o.v }" :disabled="o.disabled" @click="model = o.v">{{ o.label }}</button>
  </div>
</template>
<style scoped>
.seg { display: flex; gap: 4px; flex-wrap: wrap; }
.seg button { flex: 1 1 0; min-width: 0; padding: 7px 6px; }
.seg.small button { padding: 5px 6px; font-size: 12.5px; }
button:disabled { opacity: 0.35; cursor: not-allowed; }
</style>
