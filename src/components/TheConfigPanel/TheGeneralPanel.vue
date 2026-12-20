<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import VButton from "@/components/base/VButton.vue";
import { showError } from "@/services/errors";
import VSelector from "@/components/base/VSelector.vue";
import VToggle from "@/components/base/VToggle.vue";
import { boolean } from "@/composables/useConfig/schemas";
import { commands } from "@/services/cmds";
import { useConfig } from "@/composables/useConfig";
import {
  label,
  labelLanguage,
  loadLabelLanguage,
  setLabelLanguage,
} from "@/labels";

const emit = defineEmits<{
  busy: [value: boolean];
  refresh: [];
}>();

const logLevels = ["INFO", "DEBUG", "ERROR"];
const logLevel = ref("");
const logData = computed(() => ({
  label: label("logLevel"),
  annotation: label("logLevelDescription"),
  selectedIndex: logLevels.indexOf(logLevel.value),
  fallbackLabel: logLevel.value,
  mutable: false,
  items: logLevels.map((level) => ({ label: level, mutable: false })),
}));
const logging = useConfig(
  commands.logLevel,
  (level) => {
    logLevel.value = level;
  },
  "日志级别操作失败",
);
const selectLevel = (index: number) =>
  logging.save(() => commands.setLogLevel(logLevels[index]));
onMounted(logging.load);

const actions = ["clearWebviewData", "factoryReset"] as const;
const busy = ref(false);
async function reset(action: (typeof actions)[number]) {
  if (busy.value) return;
  busy.value = true;
  emit("busy", true);
  const factory = action === "factoryReset";
  let refresh = false;
  try {
    const confirmed = await commands.confirm(
      label(factory ? "factoryResetWarning" : "clearWebviewWarning"),
      {
        title: label(action),
        confirmLabel: label(factory ? "confirmReset" : "confirmClear"),
        cancelLabel: label("cancel"),
        readSeconds: null,
      },
    );
    if (!confirmed) return;
    // Cleanup can fail after the new settings have already been saved.
    refresh = factory;
    await commands[action]();
  } catch (cause) {
    await showError(label("resetFailed"), cause);
  } finally {
    busy.value = false;
    emit("busy", false);
    if (refresh) emit("refresh");
  }
}

const languages = ["en", "zh"] as const;
const languageData = computed(() => ({
  label: label("labelLanguage"),
  annotation: label("languageDescription"),
  selectedIndex: languages.indexOf(labelLanguage.value),
  mutable: false,
  items: [
    { label: "English", mutable: false },
    { label: "中文", mutable: false },
  ],
}));
const selectLanguage = (index: number) =>
  save(() => setLabelLanguage(languages[index]));

const skipCountdown = ref<boolean>();
const { load, save, saveField } = useConfig(
  loadLabelLanguage,
  (general) => {
    skipCountdown.value = general.skipCountdown ?? false;
  },
  "通用配置操作失败:",
);
onMounted(load);
</script>

<template>
  <div class="general-panel">
    <div class="settings-container custom-scrollbar">
      <VSelector
        class="option"
        :data="languageData"
        :methods="{ select: selectLanguage }"
      />
      <VSelector
        class="option"
        :data="logData"
        :methods="{ select: selectLevel }"
      />
      <VToggle
        v-if="skipCountdown !== undefined"
        id="skip-countdown-toggle"
        class="option"
        :model-value="skipCountdown"
        :label="label('skipCountdown')"
        :annotation="label('skipCountdownDescription')"
        @update:model-value="
          saveField(commands.setGeneral, 'skipCountdown', $event, boolean)
        "
      />
      <div v-for="action in actions" :key="action" class="option action">
        <VButton
          :label="label(action)"
          :disabled="busy"
          class="button-text"
          style="width: 65%; height: 100%"
          @click="reset(action)"
        />
      </div>
    </div>
  </div>
</template>

<style scoped>
.general-panel {
  height: 100%;
  flex: 1;
  display: flex;
  flex-direction: column;
}
.settings-container {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  gap: 5%;
  padding: 0 5%;
  overflow-y: auto;
  overscroll-behavior-y: contain;
}
.option {
  flex: 0 0 auto;
  height: 17.5%;
  width: 100%;
}
.action {
  display: flex;
  align-items: center;
  justify-content: center;
}
</style>
