<script setup lang="ts">
import { label } from "@/labels";
import ZoomInIcon from "@/assets/zoom_in.svg?component";
import ZoomOutIcon from "@/assets/zoom_out.svg?component";
import ArrowIcon from "@/assets/arrow_forward.svg?component";
import RefreshIcon from "@/assets/refresh.svg?component";
import HomeIcon from "@/assets/home.svg?component";
import { ref, computed, watch } from "vue";
import VButton from "@/components/base/VButton.vue";
import VRollTransition from "@/components/base/VRollTransition.vue";
import { commands, type NavigationState } from "@/services/cmds";
import { showError } from "@/services/errors";

const props = defineProps<{ activeTab?: string; navigation?: NavigationState }>();

// Webview 缩放控制阶梯表
const ZOOM_LEVELS = [
  0.25, 0.33, 0.5, 0.67, 0.75, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5,
  3.0, 4.0, 5.0,
];

const zoomIndex = ref(5); // 80%

/** 当前响应式缩放百分比文本 (如 '100%') */
const currentZoomText = computed(
  () => `${Math.round((ZOOM_LEVELS[zoomIndex.value] ?? 1.0) * 100)}%`,
);

const canZoomIn = computed(() => zoomIndex.value < ZOOM_LEVELS.length - 1);
const canZoomOut = computed(() => zoomIndex.value > 0);

watch([zoomIndex, () => props.activeTab], async ([newIndex]) => {
  await commands.setZoom(ZOOM_LEVELS[newIndex]).catch((e) =>
    showError("设置Webview缩放失败", e),
  );
});

const zoomIn = () => zoomIndex.value++;
const zoomOut = () => zoomIndex.value--;

const isNavigating = ref(false);
watch(() => props.navigation, () => {
  isNavigating.value = false;
});

async function navigate(action: () => Promise<unknown>, message: string) {
  if (isNavigating.value) return;
  isNavigating.value = true;
  const tab = props.activeTab;
  try {
    await action();
  } catch (error) {
    if (tab === props.activeTab) {
      isNavigating.value = false;
      await showError(message, error);
    }
  }
}
</script>

<template>
  <div class="body">
    <div class="navigation">
      <VButton
        :icon="ArrowIcon"
        :disabled="!navigation?.canGoBack || isNavigating"
        color="var(--theme-surface-accent)"
        shape="circle"
        size="20%"
        variant="translucent"
        class="back-btn"
        @click="navigate(commands.goBack, '后退失败:')"
      />
      <VButton
        :icon="ArrowIcon"
        :disabled="!navigation?.canGoForward || isNavigating"
        color="var(--theme-surface-accent)"
        shape="circle"
        size="20%"
        variant="translucent"
        @click="navigate(commands.goForward, '前进失败:')"
      />
      <VButton
        :icon="RefreshIcon"
        :disabled="isNavigating"
        color="var(--theme-surface-accent)"
        shape="circle"
        size="20%"
        variant="translucent"
        @click="navigate(commands.reload, '刷新失败:')"
      />
      <VButton
        :icon="HomeIcon"
        :disabled="isNavigating"
        color="var(--theme-surface-accent)"
        shape="circle"
        size="20%"
        variant="translucent"
        @click="navigate(commands.goHome, '跳转首页失败:')"
      />
    </div>
    <div class="capsule-slot">
      <VRollTransition
        v-slot="{ value }"
        :key="activeTab"
        :value="navigation?.url ?? ''"
        class="url-display"
      >
        <p class="url-text">{{ value }}</p>
      </VRollTransition>
      <VButton
        :icon="ZoomOutIcon"
        :disabled="!canZoomOut"
        color="var(--theme-brand)"
        shape="circle"
        size="1.75rem"
        variant="translucent"
        @click="zoomOut"
      />
      <span class="zoom-value">{{ currentZoomText }}</span>
      <VButton
        :icon="ZoomInIcon"
        :disabled="!canZoomIn"
        color="var(--theme-brand)"
        shape="circle"
        size="1.75rem"
        variant="translucent"
        @click="zoomIn"
      />
    </div>
    <div class="title">
      <VRollTransition v-slot="{ value }" :value="label('coursePage')" class="page-title">
        {{ value }}
      </VRollTransition>
    </div>
  </div>
</template>
<style scoped>
.page-title {
  width: 100%;
  height: 1.5em;
}

.page-title :deep(.roll-item) {
  justify-content: center;
}

.body {
  background-color: var(--theme-brand);
  display: flex;
  flex-direction: row;
  align-items: center;
  justify-content: flex-end;
}

.navigation {
  width: 22.5%;
  height: 100%;
  display: flex;
  flex-direction: row;
  align-items: center;
  justify-content: space-between;
  padding: 0 1%;
  box-sizing: border-box;
  margin-right: auto;
}

:deep(.navigation .icon-svg) {
  transform: scale(1.25);
}

:deep(.back-btn .icon-svg) {
  transform: rotate(180deg) scale(1.25);
}

.url-display {
  width: 70%;
  height: 100%;
  min-width: 0;
  margin-right: auto;
}

.url-text {
  width: 100%;
  min-width: 0;
  margin: 0;
  overflow: hidden;
  text-overflow: ellipsis; /* 超出部分显示省略号 ... */
  white-space: nowrap; /* 强制单行，禁止换行 */
  font-size: 1rem;
  color: var(--theme-brand-deep);
  user-select: text;
}

.zoom-value {
  width: 7.5%;
  text-align: center;
  font-size: 0.85rem;
}

.capsule-slot {
  height: 75%;
  flex: 1;
  background: var(--theme-page-gradient);
  border-radius: 999px;
  display: flex;
  align-items: center;
  overflow: hidden;
  padding: 0 2%;
  gap: 8px;
  border: 2px solid var(--theme-brand-deep);
  box-shadow: inset 0 2px 4px
    color-mix(in srgb, var(--theme-black) 25%, transparent);
}

.title {
  font-size: larger;
  width: 15%;
  color: var(--theme-surface-accent);
  display: flex;
  align-items: center;
  justify-content: center;
}
</style>
