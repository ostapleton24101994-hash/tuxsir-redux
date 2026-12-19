<script setup lang="ts">
import { profile } from "../store";
import Field from "../components/Field.vue";
import Seg from "../components/Seg.vue";
const levels = [0, 25, 50, 75, 100].map((v) => ({ v, label: v ? `${v}%` : "Off" }));
</script>
<template>
  <Field label="Left grip" path="vibration.left"><Seg v-model="profile.vibration.left" :options="levels" small /></Field>
  <Field label="Right grip" path="vibration.right"><Seg v-model="profile.vibration.right" :options="levels" small /></Field>
</template>
