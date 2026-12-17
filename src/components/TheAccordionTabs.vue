<script setup lang="ts">
import AddIcon from "@/assets/add.svg?component";
import TabAction from "./TheAccordionTabs/TabAction.vue";
import {
  computed,
  onMounted,
  onUnmounted,
  shallowRef,
  useTemplateRef,
} from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import {
  commands,
  type CourseTabs,
  type NavigationState,
} from "@/services/cmds";
import { showError } from "@/services/errors";
import AccordionTab from "./TheAccordionTabs/AccordionTab.vue";
import { useAccordionTabs } from "./TheAccordionTabs/useAccordionTabs";

const emit = defineEmits<{
  activeChange: [id: string];
  navigation: [state: NavigationState];
}>();
const state = shallowRef<CourseTabs>();
const tabs = computed(() => state.value?.items ?? []);
const leaveTab = useAccordionTabs(
  useTemplateRef<HTMLDivElement>("strip"),
  () => tabs.value.length,
  () => tabs.value.findIndex((tab) => tab.id === state.value?.active),
);

function applyTabs(next: CourseTabs) {
  const previous = state.value?.active;
  state.value = next;
  if (previous !== next.active) {
    emit("activeChange", next.active);
    emit("navigation", next.navigation);
  }
}

// Keep focusout saves and the following click in order across IPC round trips.
let pending = Promise.resolve();
function update(action: () => Promise<CourseTabs | undefined>) {
  pending = pending.then(async () => {
    try {
      const next = await action();
      if (next) applyTabs(next);
    } catch (error) {
      await showError("更新标签页失败", error);
    }
  });
}

function addTab() {
  update(() => {
    const names = new Set(tabs.value.map((tab) => tab.name));
    let serial = 1;
    while (names.has(`账号 ${serial}`)) serial++;
    return commands.openTab(`账号 ${serial}`);
  });
}

function selectTab(id: string) {
  update(() => commands.selectTab(id));
}

function renameTab(id: string, name: string) {
  update(() => commands.renameTab(id, name));
}

function closeTab(id: string) {
  update(async () => {
    // Earlier queued actions may have renamed or already removed the tab.
    const tab = tabs.value.find((item) => item.id === id);
    if (!tab || tabs.value.length === 1) return;
    const confirmed = await commands.confirm(
      `删除「${tab.name}」后，该标签页中正在运行的任务将停止，应用也将无法恢复该标签页的登录状态。`,
      {
        title: "确认删除标签页？",
        readSeconds: null,
        confirmLabel: "确认删除",
        cancelLabel: "取消",
      },
    );
    if (confirmed) return commands.closeTab(id);
  });
}

const unlisteners: UnlistenFn[] = [];
onMounted(async () => {
  try {
    // Selection commits under cover, while the command still awaits reveal.
    unlisteners.push(
      await listen<CourseTabs>("course-tabs-changed", ({ payload }) =>
        applyTabs(payload),
      ),
    );
    unlisteners.push(
      await listen<[string, NavigationState]>(
        "navigation-update",
        ({ payload: [id, navigation] }) => {
          // A new page can finish loading before its tab command returns.
          void pending.then(() => {
            if (id === state.value?.active) emit("navigation", navigation);
          });
        },
      ),
    );
  } catch (error) {
    void showError("注册标签页监听失败", error);
  }
  update(commands.courseTabs);
});
onUnmounted(() => unlisteners.forEach((unlisten) => unlisten()));
</script>

<template>
  <div class="tab-list">
    <div
      ref="strip"
      class="strip"
    >
      <TransitionGroup
        :css="false"
        @leave="leaveTab"
      >
        <AccordionTab
          v-for="tab in tabs"
          :key="tab.id"
          :tab-id="tab.id"
          :name="tab.name"
          :closable="tabs.length > 1"
          :active="state?.active === tab.id"
          @select="selectTab(tab.id)"
          @update:name="renameTab(tab.id, $event)"
          @close="closeTab(tab.id)"
        />
      </TransitionGroup>
    </div>
    <TabAction
      class="add"
      :disabled="!state?.canOpen"
      :icon="AddIcon"
      aria-label="添加账号"
      @click="addTab"
    />
  </div>
</template>

<style scoped>
.tab-list {
  container-type: inline-size;
  box-sizing: border-box;
  padding-right: 3vh;
  display: flex;
  color: var(--theme-brand-deep);
  font-size: min(0.875rem, 1.8vh);
}

.strip {
  display: flex;
  min-width: 0;
  overflow: clip;
}

.add {
  margin-right: -3vh;
  position: relative;
  isolation: isolate;
  height: 100%;
  --icon-size: 1.6vh;
}

.add::before {
  content: "";
  position: absolute;
  inset: 0;
  z-index: -1;
  background-color: color-mix(in srgb, var(--theme-black) 8%, transparent);
  opacity: 0;
  transition: opacity 150ms ease;
}

.add:enabled:hover::before {
  opacity: 1;
}

@media (prefers-reduced-motion: reduce) {
  .add::before {
    transition: none;
  }
}
</style>
