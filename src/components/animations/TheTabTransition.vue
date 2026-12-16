<script setup lang="ts">
import { emitTo } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { gsap } from "gsap";
import { onMounted, onUnmounted, useTemplateRef } from "vue";

type Phase = "cover" | "reveal" | "reset";
const first = useTemplateRef("first");
const second = useTemplateRef("second");
const motion = { progress: 0 };
let pendingCover: gsap.Callback | undefined;
let tween: gsap.core.Tween | undefined;
let frame: number;
const webview = getCurrentWebview();

// Clip both copies of the same stationary gradient around a rotating slit.
// Coordinates are percentages so resizing also scales a paused midpoint.
function draw() {
  if (motion.progress === 0 || motion.progress === 1) {
    first.value!.style.clipPath = second.value!.style.clipPath = "inset(100%)";
    return;
  }
  const progress = motion.progress;
  const t = 2 * Math.min(progress, 1 - progress);
  // Sweep the long edge from the far corner to 51% for a small overlap.
  // The other endpoint travels down the side, then onto the opposite edge.
  const near = 100 - 49 * t;
  const far = 102 - near - (100 * (1 - t)) / t;
  const height = far < 0 ? (100 * near) / (near - far) : 100;
  const y = progress <= 0.5 ? 0 : 100;
  const endY = y === 0 ? height : 100 - height;
  const endX = Math.max(0, far);
  first.value!.style.clipPath = `polygon(${near}% ${y}%, ${endX}% ${endY}%, 0% ${endY}%, 0% ${y}%)`;
  second.value!.style.clipPath = `polygon(${100 - near}% ${100 - y}%, ${100 - endX}% ${100 - endY}%, 100% ${100 - endY}%, 100% ${100 - y}%)`;
}

function stop() {
  if (pendingCover) gsap.ticker.remove(pendingCover);
  pendingCover = undefined;
  tween?.kill();
  cancelAnimationFrame(frame);
}

function animate(covering: boolean, reply: string) {
  tween = gsap.to(motion, {
    progress: covering ? 0.5 : 1,
    duration: window.matchMedia("(prefers-reduced-motion: reduce)").matches
      ? 0
      : 0.4,
    ease: "power1.inOut",
    onUpdate: draw,
    onComplete() {
      // Allow the fully covered frame to paint before Rust moves the WebView.
      frame = requestAnimationFrame(() => {
        frame = requestAnimationFrame(() => {
          void emitTo(webview.label, reply).catch((error) =>
            console.error("课程切换动画回执失败", error),
          );
        });
      });
    },
  });
}

function play([phase, reply]: [Phase, string]) {
  stop();
  const covering = phase === "cover";
  motion.progress = covering || phase === "reset" ? 0 : 0.5;
  draw();
  if (phase === "reset") return;
  if (covering) {
    // The hidden WebView can miss ticks. Let GSAP advance its clock before
    // it assigns a start time, or the first frame consumes the hidden gap.
    pendingCover = gsap.ticker.add(() => animate(true, reply), true);
  } else {
    animate(false, reply);
  }
}

let listening: Promise<() => void>;
onMounted(() => {
  listening = webview.listen<[Phase, string]>("tab-transition", ({ payload }) =>
    play(payload),
  );
});
onUnmounted(() => {
  stop();
  void listening.then((unlisten) => unlisten());
});
</script>

<template>
  <div
    ref="first"
    class="panel"
  ></div>
  <div
    ref="second"
    class="panel"
  ></div>
</template>

<style scoped>
.panel {
  position: fixed;
  inset: 0;
  z-index: 1;
  background: var(--theme-button-gradient);
  clip-path: inset(100%);
}
</style>
