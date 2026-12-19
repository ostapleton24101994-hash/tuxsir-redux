<script setup lang="ts">
import { liveStale } from "../store";
</script>
<template>
  <p v-if="liveStale" class="hint">No live input from the controller. The controller only sends it while its gamepad driver is running (the kernel's xpad, padctl or Steam Input). Your settings still save normally.</p>
</template>
<style scoped>
.hint { margin: 0; padding: 8px 10px; border-radius: 8px; background: #3a2f1a; color: #e9b949; font-size: 12.5px; }
</style>
