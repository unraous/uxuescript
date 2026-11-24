<script setup lang="ts">
import { onUnmounted, ref, watch } from "vue";

const props = defineProps<{ value: string | number }>();
defineSlots<{ default(props: { value: string | number }): unknown }>();

const current = ref<string | number | null>(props.value);
const incoming = ref<string | number | null>(null);
const duration = 200;
let disposed = false;
let transitionTimer: ReturnType<typeof setTimeout> | null = null;

const cleanupTimer = () => {
  if (transitionTimer !== null) clearTimeout(transitionTimer);
  transitionTimer = null;
};

const commitTransition = () => {
  if (disposed || incoming.value === null) return;
  cleanupTimer();
  current.value = incoming.value;
  incoming.value = null;
};

const startEnter = () => {
  cleanupTimer();
  current.value = null;
  transitionTimer = setTimeout(commitTransition, duration + 40);
};

const startTransition = () => {
  if (disposed || incoming.value !== null || props.value === current.value)
    return;
  incoming.value = props.value;
  transitionTimer = setTimeout(startEnter, duration + 40);
};

const onAnimationEnd = (event: AnimationEvent) => {
  if (event.target !== event.currentTarget) return;
  const element = event.currentTarget as HTMLElement;
  if (event.animationName !== getComputedStyle(element).animationName) return;
  if (current.value === null) commitTransition();
  else startEnter();
};

// 提交后等上一轮入场节点卸载，再读取最新值。
watch([() => props.value, incoming], startTransition, { flush: "post" });
onUnmounted(() => {
  disposed = true;
  cleanupTimer();
});
</script>

<template>
  <div
    class="roll-viewport"
    :style="{ '--roll-duration': `${duration}ms` }"
  >
    <div
      v-if="current !== null"
      class="roll-item"
      :class="{ 'roll-out': incoming !== null }"
      @animationend="onAnimationEnd"
    >
      <slot :value="current" />
    </div>
    <div
      v-if="current === null && incoming !== null"
      class="roll-item roll-in"
      @animationend="onAnimationEnd"
    >
      <slot :value="incoming" />
    </div>
  </div>
</template>

<style scoped>
.roll-viewport {
  container-type: size;
  position: relative;
  overflow: hidden;
  min-width: 0;
  display: grid;
  grid-template-areas: "stack";
  grid-template-columns: minmax(0, 1fr);
  align-items: center;
}

.roll-item {
  grid-area: stack;
  width: 100%;
  min-width: 0;
  display: flex;
  align-items: center;
  text-align: inherit;
}

/* 位移覆盖容器高度与内容自身高度，适应不同字号和多行内容。 */
.roll-out {
  animation: rollOut var(--roll-duration) ease-in forwards;
}

.roll-in {
  animation: rollIn var(--roll-duration) cubic-bezier(0.25, 1, 0.5, 1) forwards;
}

@keyframes rollOut {
  from {
    transform: translateY(0);
  }
  to {
    transform: translateY(calc(100% + 100cqh));
  }
}

@keyframes rollIn {
  from {
    transform: translateY(calc(-100% - 100cqh));
  }
  to {
    transform: translateY(0);
  }
}
</style>
