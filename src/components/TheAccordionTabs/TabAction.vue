<script setup lang="ts">
import { useScaleFeedback } from "@/composables/useScaleFeedback";
import type { Component } from "vue";

defineProps<{ icon: Component }>();

const feedback = useScaleFeedback({
  targetSelector: "svg",
  hoverScale: 1.25,
  pressScale: 0.85,
});
</script>

<template>
  <button
    class="accordion-tab-action"
    type="button"
    @pointerenter="feedback.handlePointerEnter"
    @pointerleave="feedback.handlePointerLeave"
    @pointerdown="feedback.handlePointerDown"
    @pointerup="feedback.handlePointerUp"
  >
    <component
      :is="icon"
      class="accordion-tab-action-icon"
      aria-hidden="true"
    />
  </button>
</template>

<style>
.accordion-tab-action {
  appearance: none;
  box-sizing: border-box;
  flex: none;
  width: 3vh;
  height: 75%;
  display: grid;
  place-items: center;
  padding: 0;
  border: 0;
  border-radius: 0;
  background: transparent;
  color: var(--action-color, inherit);
  cursor: pointer;
}

.accordion-tab-action-icon {
  width: var(--icon-size, 60%);
  height: var(--icon-size, 60%);
  fill: currentColor;
}

.accordion-tab-action:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}
</style>
