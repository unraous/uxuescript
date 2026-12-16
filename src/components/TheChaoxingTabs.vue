<script setup lang="ts">
import AddIcon from "@/assets/add.svg?component";
import TabAction from "./TheChaoxingTabs/TabAction.vue";
import { ref, watch } from "vue";
import ChaoxingTab from "./TheChaoxingTabs/ChaoxingTab.vue";

const tabs = ref(
  ["学习通首页", "高等数学", "大学英语"].map((name, id) => ({ id, name })),
);
const activeId = ref<number | undefined>(1);
const strip = ref<HTMLDivElement>();
let nextId = tabs.value.length;
let serial = 0;

function revealActiveTab() {
  strip.value?.querySelector(".active:not(.tab-leave-active)")?.scrollIntoView({
    block: "nearest",
    inline: "nearest",
  });
}

watch(activeId, revealActiveTab, { flush: "post" });

function onTabTransitionEnd(event: TransitionEvent) {
  if (event.propertyName === "flex-shrink") revealActiveTab();
}

function addTab() {
  const name = `新标签页 ${++serial}`;
  const id = nextId++;
  tabs.value.push({ id, name });
  activeId.value = id;
}

function closeTab(index: number) {
  const [closed] = tabs.value.splice(index, 1);
  if (closed.id === activeId.value) {
    activeId.value = tabs.value[index]?.id ?? tabs.value[index - 1]?.id;
  }
}
</script>

<template>
  <div class="tab-list">
    <div
      ref="strip"
      class="strip"
      @transitionend="onTabTransitionEnd"
    >
      <TransitionGroup
        name="tab"
        @after-enter="revealActiveTab"
        @after-leave="revealActiveTab"
      >
        <ChaoxingTab
          v-for="(tab, index) in tabs"
          :key="tab.id"
          v-model:name="tab.name"
          :active="activeId === tab.id"
          @select="activeId = tab.id"
          @close="closeTab(index)"
        />
      </TransitionGroup>
    </div>
    <TabAction
      class="add"
      :icon="AddIcon"
      aria-label="新建标签页"
      @click="addTab"
    />
  </div>
</template>

<style scoped>
.tab-list {
  display: flex;
  color: var(--theme-brand-deep);
  font-size: min(0.875rem, 1.8vh);
}

.strip {
  display: flex;
  overflow-x: auto;
  scrollbar-width: none;
}

.add {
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

.add:hover::before {
  opacity: 1;
}

@media (prefers-reduced-motion: reduce) {
  .add::before {
    transition: none;
  }
}
</style>
