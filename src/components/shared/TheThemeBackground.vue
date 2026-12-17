<script setup lang="ts">
import { onMounted, useTemplateRef } from "vue";

const background = useTemplateRef("background");

onMounted(() => {
  // WebViews have different timeline origins. Align each full round trip
  // to the same epoch so both position and direction match during the fade.
  for (const animation of background.value!.getAnimations({ subtree: true })) {
    const duration = animation.effect?.getTiming().duration;
    if (typeof duration === "number") {
      animation.startTime = -(performance.timeOrigin % (2 * duration));
    }
  }
});
</script>

<template>
  <div ref="background" class="theme-background" aria-hidden="true" />
</template>

<style scoped>
.theme-background {
  position: absolute;
  inset: 0;
  overflow: clip;
  pointer-events: none;
  z-index: -1;
  background: var(--theme-page-gradient);
}

.theme-background::before,
.theme-background::after {
  content: "";
  position: absolute;
  inset: 0 -12%;
}

.theme-background::before {
  background-image: linear-gradient(
    204deg,
    rgb(185 185 185 / 3%) 5%,
    rgb(9 9 9 / 3%) 5% 20%,
    rgb(247 247 247 / 3%) 20%
  );
}

.theme-background::after {
  background-image: linear-gradient(
    101deg,
    rgb(10 10 10 / 3%) 22%,
    rgb(227 227 227 / 3%) 22% 65%,
    rgb(80 80 80 / 3%) 65%
  );
}

@media (prefers-reduced-motion: no-preference) {
  .theme-background::before {
    animation: drift 14s ease-in-out infinite alternate;
  }

  .theme-background::after {
    animation: drift 19s ease-in-out infinite alternate-reverse;
  }
}

@keyframes drift {
  from {
    transform: translateX(-9vw);
  }
  to {
    transform: translateX(9vw);
  }
}
</style>
