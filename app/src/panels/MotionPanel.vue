<script setup lang="ts">
import { ref } from "vue";
import { profile } from "../store";
import Field from "../components/Field.vue";
import Seg from "../components/Seg.vue";
import KeyPicker from "../components/KeyPicker.vue";
import ShapingEditor from "../components/ShapingEditor.vue";
const which = ref<"aim" | "tilt">("aim");
const act = [{ v: "off", label: "Off" }, { v: "hold", label: "Hold" }, { v: "toggle", label: "Press to switch" }, { v: "always", label: "Always on" }];
const axis = [{ v: "yaw", label: "Yaw" }, { v: "roll", label: "Roll" }, { v: "yaw_roll", label: "Yaw + roll" }];
</script>
<template>
  <Seg v-model="which" :options="[{ v: 'aim', label: 'Aim' }, { v: 'tilt', label: 'Tilt' }]" />
  <div :key="which" class="stack">
    <Field label="Activate" :path="`motion.${which}.activate`"><Seg v-model="profile.motion[which].activate" :options="act" small /></Field>
    <Field label="Activate button" :path="`motion.${which}.activate_button`"><KeyPicker v-model="profile.motion[which].activate_button" allow-none /></Field>
    <Field label="X axis follows" :path="`motion.${which}.x_axis`"><Seg v-model="profile.motion[which].x_axis" :options="axis" small /></Field>
    <ShapingEditor v-model="profile.motion[which]" :path="`motion.${which}`" />
  </div>
</template>
<style scoped>.stack { display: contents; }</style>
