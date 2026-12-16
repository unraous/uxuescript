<script setup lang="ts">
import AddIcon from "@/assets/add.svg?component";
import TabAction from "./TheChaoxingTabs/TabAction.vue";
import { computed, onMounted, shallowRef, useTemplateRef } from "vue";
import { commands, type CourseTabs } from "@/services/cmds";
import { showError } from "@/services/errors";
import ChaoxingTab from "./TheChaoxingTabs/ChaoxingTab.vue";
import { useTabCurtain } from "./TheChaoxingTabs/useTabCurtain";

const emit = defineEmits<{ activeChange: [id: string] }>();
const state = shallowRef<CourseTabs>();
const tabs = computed(() => state.value?.items ?? []);
const leaveTab = useTabCurtain(
  useTemplateRef<HTMLDivElement>("strip"),
  () => tabs.value.length,
  () => tabs.value.findIndex((tab) => tab.id === state.value?.active),
);

// Keep focusout saves and the following click in order across IPC round trips.
let pending = Promise.resolve();
function update(action: () => Promise<CourseTabs>) {
  pending = pending.then(async () => {
    try {
      const next = await action();
      const previous = state.value?.active;
      state.value = next;
      if (previous !== next.active) emit("activeChange", next.active);
    } catch (error) {
      await showError("更新标签页失败", error);
    }
  });
}

function addTab() {
  update(() => {
    const names = new Set(tabs.value.map((tab) => tab.name));
    let serial = 1;
    while (names.has(`新标签页 ${serial}`)) serial++;
    return commands.openTab(`新标签页 ${serial}`);
  });
}

function selectTab(id: string) {
  update(() => commands.selectTab(id));
}

function renameTab(id: string, name: string) {
  update(() => commands.renameTab(id, name));
}

function closeTab(id: string) {
  update(() => commands.closeTab(id));
}

onMounted(() => update(commands.courseTabs));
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
        <ChaoxingTab
          v-for="tab in tabs"
          :key="tab.id"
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
      aria-label="新建标签页"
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
