<script setup lang="ts">
// "Copy to the other side" button (left stick to right, LT to RT). It's one
// normal live edit, so Undo takes it back.
defineProps<{ from: string; to: string; note?: string }>();
const emit = defineEmits<{ copy: [] }>();
</script>
<template>
  <div class="cp"><button @click="emit('copy')">Copy {{ from }} → {{ to }}</button><small v-if="note">{{ note }}</small></div>
</template>
<style scoped>
.cp { display: flex; align-items: center; gap: 10px; }
.cp button { padding: 5px 12px; font-size: 13px; flex-shrink: 0; }
small { color: #8b8f98; font-size: 12px; }
</style>
