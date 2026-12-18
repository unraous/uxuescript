<script setup lang="ts">
import CloseIcon from "@/assets/close.svg?component";
import MinimizeIcon from "@/assets/remove.svg?component";
import { animateScale } from "@/composables/useScaleFeedback";
import { label } from "@/labels";
import { commands } from "@/services/cmds";
import { ref } from "vue";

defineProps<{
  appTitle: string;
}>();


const isMacOS = /Macintosh|Mac OS X/i.test(navigator.userAgent);
const controls = isMacOS
  ? (["close", "minimize"] as const)
  : (["minimize", "close"] as const);

const animateIcon = (
  event: PointerEvent,
  scale: number,
  duration: number,
  ease: string,
) => {
  const icon = (event.currentTarget as HTMLElement).querySelector("svg");
  if (icon) animateScale(icon, scale, { duration, ease });
};

const handleIconPointerEnter = (event: PointerEvent) =>
  animateIcon(event, 1.3, 0.75, "elastic.out");
const handleIconPointerLeave = (event: PointerEvent) =>
  animateIcon(event, 1, 0.5, "back.out");
const handleIconPointerDown = (event: PointerEvent) =>
  animateIcon(event, 0.95, 0.25, "power1.out");
const handleIconPointerUp = (event: PointerEvent) =>
  animateIcon(event, 1.3, 0.75, "elastic.out");

const pending = ref({ close: false, minimize: false });
const runControl = async (action: (typeof controls)[number]) => {
  if (pending.value[action]) return;
  pending.value[action] = true;
  try {
    await commands[action]();
  } finally {
    pending.value[action] = false;
  }
};
</script>

<template>
  <header class="menu-bar" :class="{ macos: isMacOS }">
    <div class="title">
      {{ appTitle }}
    </div>
    <button
      v-for="action in controls"
      :key="action"
      type="button"
      :aria-label="label(action === 'close' ? 'closeApp' : isMacOS ? 'hideApp' : 'minimizeApp')"
      @click="runControl(action)"
      @pointerenter="handleIconPointerEnter"
      @pointerleave="handleIconPointerLeave"
      @pointerdown="handleIconPointerDown"
      @pointerup="handleIconPointerUp"
    >
      <CloseIcon v-if="action === 'close'" class="icon" />
      <MinimizeIcon v-else class="icon" />
    </button>
  </header>
</template>

<style scoped>
.menu-bar {
  background-color: transparent;
  display: flex;
  flex-direction: row;
  justify-content: flex-end;
  position: relative;
}

.menu-bar.macos {
  justify-content: flex-start;
}

.title {
  position: absolute;
  left: 50%;
  top: 50%;
  transform: translate(-50%, -50%);
  color: var(--theme-brand);
  letter-spacing: 1px;
  -webkit-text-stroke: 1px currentColor;
  font-size: 2rem;
}

button {
  aspect-ratio: 1;
  border: none;
  border-radius: 0%;
  background-color: transparent;
  color: var(--theme-brand);
  height: 100%;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: all 0.25s ease-out;
}

.icon {
  width: 40%;
  height: 40%;
}

/* 悬停状态 */
button:hover {
  background-color: var(--theme-brand);
  color: var(--theme-on-brand-hover);
}
</style>
