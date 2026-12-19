<script setup lang="ts">
import { ref } from "vue";
import { profile } from "../store";
import Field from "../components/Field.vue";
import Seg from "../components/Seg.vue";
import ShapingEditor from "../components/ShapingEditor.vue";
const side = ref<"left_stick" | "right_stick">("left_stick");
</script>
<template>
  <Seg v-model="side" :options="[{ v: 'left_stick', label: 'Left stick' }, { v: 'right_stick', label: 'Right stick' }]" />
  <Field label="Trajectory" :path="side + '.trajectory'">
    <Seg v-model="profile[side].trajectory" :options="[{ v: 'circle', label: 'Circle' }, { v: 'raw', label: 'Raw' }]" small />
  </Field>
  <ShapingEditor :key="side" v-model="profile[side]" :path="side" />
</template>
