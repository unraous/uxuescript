<script setup lang="ts">
import CancelIcon from "@/assets/cancel.svg?component";
import SaveIcon from "@/assets/save.svg?component";
import CloseIcon from "@/assets/close.svg?component";
import EditIcon from "@/assets/edit.svg?component";
import { gsap } from "gsap";
import { nextTick, ref, watch } from "vue";
import TabAction from "./TabAction.vue";

const props = defineProps<{
  active: boolean;
}>();

const emit = defineEmits<{ select: []; close: [] }>();
const name = defineModel<string>("name", { required: true });
const editor = ref<HTMLInputElement>();
const draft = ref<string | null>(null);

const motion = { yPercent: 80, opacity: 0, duration: 0.42 };

function enterActions(element: Element, done: () => void) {
  const group = element as HTMLElement;
  if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
    group.inert = false;
    done();
    return;
  }
  group.inert = true;
  gsap.from(group, {
    ...motion,
    ease: "back.out(2.5)",
    clearProps: "transform,opacity",
    onComplete() {
      group.inert = false;
      done();
    },
  });
}

function leaveActions(element: Element, done: () => void) {
  const group = element as HTMLElement;
  group.inert = true;
  if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
    // Let Vue mount the out-in placeholder before replacing it.
    queueMicrotask(done);
    return;
  }
  gsap.to(group, {
    ...motion,
    ease: "back.in(2.5)",
    overwrite: true,
    onComplete: done,
  });
}

async function startRename() {
  draft.value = name.value;
  await nextTick();
  editor.value!.focus();
  editor.value!.select();
}

function saveRename() {
  const value = draft.value?.trim();
  if (value) name.value = value;
  draft.value = null;
}

function leaveEditor(event: FocusEvent) {
  const tab = event.currentTarget as HTMLElement;
  if (event.relatedTarget instanceof Node && tab.contains(event.relatedTarget))
    return;
  saveRename();
}

watch(
  () => props.active,
  (active) => {
    if (!active) saveRename();
  },
);
</script>

<template>
  <div
    class="tab-container"
    :class="{ active }"
    @focusout="leaveEditor"
    @keydown.esc="!$event.isComposing && (draft = null)"
  >
    <input
      v-if="draft !== null"
      ref="editor"
      v-model="draft"
      class="name"
      aria-label="标签页名称"
      @keydown.enter="!$event.isComposing && saveRename()"
    />
    <button
      v-else
      class="name"
      type="button"
      :title="name"
      :aria-pressed="active"
      @click="emit('select')"
    >
      {{ name }}
    </button>
    <Transition
      mode="out-in"
      :css="false"
      @leave="leaveActions"
      @enter="enterActions"
    >
      <div
        :key="draft !== null ? 'edit' : 'view'"
        class="actions"
      >
        <template v-if="draft !== null">
          <TabAction
            :icon="SaveIcon"
            aria-label="保存"
            :disabled="!draft.trim()"
            @pointerdown.prevent
            @click="saveRename"
          />
          <TabAction
            :icon="CancelIcon"
            aria-label="取消"
            @pointerdown.prevent
            @click="draft = null"
          />
        </template>
        <template v-else>
          <Transition
            :css="false"
            @enter="enterActions"
          >
            <TabAction
              v-if="active"
              :icon="EditIcon"
              :aria-label="`重命名${name}`"
              @click="startRename"
            />
          </Transition>
          <TabAction
            :icon="CloseIcon"
            :aria-label="`关闭${name}`"
            @click="emit('close')"
          />
        </template>
      </div>
    </Transition>
  </div>
</template>

<style scoped>
/* Animate selection independently of the palette transitions on :root. */
@property --chaoxing-tab-selection {
  syntax: "<percentage>";
  inherits: true;
  initial-value: 0%;
}

.tab-container {
  --action-color: color-mix(
    in srgb,
    var(--theme-white) var(--chaoxing-tab-selection),
    var(--theme-brand)
  );
  position: relative;
  isolation: isolate;
  user-select: none;
  display: flex;
  align-items: center;
  overflow: hidden;
  width: 10rem;
  min-width: 6em;
  box-sizing: border-box;
  background-color: color-mix(
    in srgb,
    var(--theme-brand) var(--chaoxing-tab-selection),
    transparent
  );
  color: color-mix(
    in srgb,
    var(--theme-white) var(--chaoxing-tab-selection),
    var(--theme-brand-deep)
  );
  border-right: 1px solid
    color-mix(in srgb, var(--theme-brand) 25%, transparent);
  cursor: pointer;
  transition:
    flex-shrink 240ms cubic-bezier(0.4, 0, 0.2, 1),
    --chaoxing-tab-selection 150ms ease-in-out;
}

.tab-enter-active,
.tab-leave-active {
  transition:
    width 240ms cubic-bezier(0.4, 0, 0.2, 1),
    min-width 240ms cubic-bezier(0.4, 0, 0.2, 1),
    opacity 160ms ease;
}

.tab-enter-from,
.tab-leave-to {
  width: 0;
  min-width: 0;
  opacity: 0;
}

.tab-leave-active {
  pointer-events: none;
}

.tab-container::before {
  content: "";
  position: absolute;
  inset: 0;
  z-index: -1;
  background-color: color-mix(in srgb, var(--theme-black) 8%, transparent);
  transform: scaleX(0);
  transform-origin: left;
  transition: transform 150ms ease-out;
}

.tab-container:hover:not(.active)::before {
  transform: scaleX(1);
}

.active {
  flex-shrink: 0;
  --chaoxing-tab-selection: 100%;
}

.actions {
  flex: none;
  display: flex;
  align-items: center;
  height: 100%;
}

input.name {
  appearance: none;
  user-select: text;
  outline: none;
  caret-color: currentColor;
}

.name {
  box-sizing: border-box;
  height: 100%;
  border: 0;
  border-radius: 0;
  background-color: transparent;
  color: inherit;
  font: inherit;

  flex: 1;
  min-width: 0;
  padding: 0 0.75em;
  text-align: left;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

button.name {
  cursor: pointer;
}

@media (prefers-reduced-motion: reduce) {
  .tab-container,
  .tab-container::before {
    transition: none;
  }
}
</style>
