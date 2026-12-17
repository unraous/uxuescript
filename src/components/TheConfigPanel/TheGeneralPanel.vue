<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import VButton from "@/components/base/VButton.vue";
import { showError } from "@/services/errors";
import VSelector from "@/components/base/VSelector.vue";
import VInput from "@/components/base/VInput.vue";
import VToggle from "@/components/base/VToggle.vue";
import { commands, type GeneralConfig } from "@/services/cmds";
import { useConfig } from "@/composables/useConfig";
import { boolean, nonZeroU32 } from "@/composables/useConfig/schemas";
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

const concurrency = ref("");
const batchSize = ref("");
const generalConfig = ref<GeneralConfig>();
const { load, save, saveField } = useConfig(
  loadLabelLanguage,
  (general) => {
    generalConfig.value = general;
    concurrency.value = String(general.concurrency ?? 10);
    batchSize.value = String(general.batchSize ?? 5);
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
      <VToggle
        v-if="generalConfig"
        id="old-home-toggle"
        :model-value="generalConfig.oldHome ?? false"
        :label="label('oldHome')"
        annotation="开启后使用旧版学习通主页；关闭后使用新版。下次点击 Home 或启动应用时生效。"
        class="option"
        @update:model-value="
          saveField(commands.setGeneral, 'oldHome', $event, boolean)
        "
      />
      <VInput
        id="model-concurrency"
        v-model="concurrency"
        pattern="[0-9]*"
        :label="label('modelConcurrency')"
        annotation="同时发送的答题请求上限，默认 10。遇到限流后，本次求解会降为串行重试；这与课程设置中的操作等待时间不同。修改从下一次求解生效。"
        class="option number-input"
        @change="
          saveField(commands.setGeneral, 'concurrency', concurrency, nonZeroU32)
        "
      />
      <VInput
        id="model-batch-size"
        v-model="batchSize"
        pattern="[0-9]*"
        :label="label('modelBatchSize')"
        annotation="每次请求最多包含的题目数，默认 5。题目较长或包含图片时可减小；数值越大，单次请求的上下文和输出需求越高。修改从下一次求解生效。"
        class="option number-input"
        @change="
          saveField(commands.setGeneral, 'batchSize', batchSize, nonZeroU32)
        "
      />
      <VSelector
        class="option"
        :data="logData"
        :methods="{ select: selectLevel }"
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
.number-input :deep(.input-field) {
  text-align: center;
}
</style>
