<script setup lang="ts">
const model = defineModel<boolean>();
</script>
<template>
  <button class="tog" :class="{ on: model }" role="switch" :aria-checked="model" @click="model = !model"><i></i></button>
</template>
<style scoped>
.tog { width: 42px; height: 24px; padding: 0; border-radius: 12px; position: relative; background: #2a2d33; }
.tog i { position: absolute; top: 3px; left: 3px; width: 16px; height: 16px; border-radius: 50%; background: #9a9da6; transition: left 0.15s, background 0.15s; }
.tog.on { background: var(--accent); border-color: var(--accent); }
.tog.on i { left: 21px; background: #fff; }
</style>
