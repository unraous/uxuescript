import { readonly, ref } from "vue";
import { commands, type LabelLanguage } from "@/services/cmds";
import type { ThemeName } from "@/theme";

const language = ref<LabelLanguage>("en");
export const labelLanguage = readonly(language);

const labels = {
  muteCourse: { en: "Mute Video", zh: "自动静音" },
  lockPlayspeed: { en: "Speed Lock", zh: "锁定倍速" },
  switchingCd: { en: "Delay", zh: "等待时间" },
  provider: { en: "Provider", zh: "模型供应商" },
  model: { en: "Model", zh: "模型" },
  global: { en: "Global", zh: "全局" },
  modelConcurrency: { en: "Concurrency", zh: "请求并发数" },
  modelBatchSize: { en: "Batch Size", zh: "每批题数" },
  oldHome: { en: "Legacy Home", zh: "旧版主页" },
  endpoint: { en: "Endpoint", zh: "请求地址" },
  apiKey: { en: "API Key", zh: "API 密钥" },
  labelLanguage: { en: "Language", zh: "语言" },
  tabApi: { en: "API", zh: "模型" },
  tabCourse: { en: "Course", zh: "课程" },
  tabTheme: { en: "Theme", zh: "主题" },
  tabGeneral: { en: "General", zh: "通用" },
  configSections: { en: "Configuration sections", zh: "设置分类" },
  configuration: { en: "Configuration", zh: "配置" },
  confirmation: { en: "Confirmation", zh: "确认" },
  save: { en: "Save", zh: "保存" },
  logLevel: { en: "Log Level", zh: "日志级别" },
  skipCountdown: { en: "Skip Countdown", zh: "跳过读秒" },
  skipCountdownDescription: {
    en: "Allow immediate confirmation without waiting for the countdown.",
    zh: "跳过确认弹窗的阅读倒计时，允许立即确认。",
  },
  logLevelDescription: {
    en: "Controls Rust application logs after restart. WebView logs are unaffected.",
    zh: "控制 Rust 应用日志，重启后生效。WebView 日志不受影响。",
  },
  clearWebviewData: { en: "Clear WebView Data", zh: "清除 WebView 数据" },
  factoryReset: { en: "Factory Reset", zh: "恢复出厂设置" },
  confirmClear: { en: "Clear", zh: "确认清除" },
  confirmReset: { en: "Reset", zh: "确认重置" },
  clearWebviewWarning: {
    en: "This will stop all tasks, clear all WebView data and replace every account tab with one signed-out tab. Settings and logs will be kept. This cannot be undone.",
    zh: "将停止所有任务，清除全部 WebView 数据，并将所有账号标签替换为一个未登录的新账号。保留设置和日志。此操作无法撤销。",
  },
  factoryResetWarning: {
    en: "This will stop all tasks, clear WebView data, replace all account tabs with one signed-out tab and reset all settings, including API keys and custom models. Logs will be kept. This cannot be undone.",
    zh: "将停止所有任务，清除全部 WebView 数据，仅保留一个未登录的新账号，并重置所有设置，包括 API 密钥和自定义模型。保留历史日志。此操作无法撤销。",
  },
  resetFailed: { en: "Reset incomplete", zh: "重置未完成" },
  testConnection: { en: "Test Connection", zh: "测试连接" },
  testing: { en: "Testing...", zh: "检测中···" },
  connectionFailed: { en: "Connection failed:", zh: "连接失败：" },
  connectionSuccess: {
    en: "Connection successful.\nThe model answered the test question.",
    zh: "连接成功。\n已收到模型对测试问题的有效回答，当前 API 与模型可正常用于答题。",
  },
  cancel: { en: "Cancel", zh: "取消" },
  create: { en: "New", zh: "新增" },
  edit: { en: "Edit", zh: "编辑" },
  remove: { en: "Delete", zh: "删除" },
  colorTheme: { en: "Color theme", zh: "配色主题" },
  userGuide: { en: "User Guide", zh: "使用指南" },
  coursePending: { en: "Pending . . .", zh: "课程待加载···" },
  chapterPending: { en: "Chapter not ready", zh: "章节待加载" },
  taskPending: { en: "Task not ready", zh: "任务点待加载" },
  tasksFinished: { en: "All done", zh: "所有任务点均已完成" },
  videoTask: { en: "Video", zh: "视频" },
  audioTask: { en: "Audio", zh: "音频" },
  pdfTask: { en: "Document", zh: "文档" },
  quizTask: { en: "Quiz", zh: "测验" },
  otherTask: { en: "Other", zh: "其他" },
  coursePage: { en: "Course", zh: "课程页面" },
  closeApp: { en: "Close", zh: "关闭" },
  hideApp: { en: "Hide", zh: "隐藏应用" },
  minimizeApp: { en: "Minimize", zh: "最小化" },
  dataDirectory: { en: "Logs & Config", zh: "日志/配置目录" },
  languageDescription: {
    en: "认真的，你真的确定要改这个选项吗",
    zh: "好吧，这是你的自由",
  },
} as const;

const flowerNames = {
  gentian: { en: "Gentian", zh: "青嵐" },
  delphinium: { en: "Delphinium", zh: "翠雀" },
  camellia: { en: "Camellia", zh: "山茶" },
  gardenia: { en: "Gardenia", zh: "梔子" },
  marigold: { en: "Marigold", zh: "金盞" },
  cornflower: { en: "Cornflower", zh: "矢車" },
  charcoal: { en: "Charcoal", zh: "墨石" },
  iris: { en: "Iris", zh: "鳶尾" },
  dahlia: { en: "Dahlia", zh: "金蕊" },
  poppy: { en: "Jade Vine", zh: "碧蘿" },
  peony: { en: "Peony", zh: "胭脂" },
  wisteria: { en: "Wisteria", zh: "紫藤" },
  lotus: { en: "Lotus", zh: "蓮華" },
  hydrangea: { en: "Hydrangea", zh: "繡球" },
  campsis: { en: "Trumpet Vine", zh: "凌霄" },
  begonia: { en: "Begonia", zh: "海棠" },
  hibiscus: { en: "Hibiscus", zh: "木槿" },
  strelitzia: { en: "Strelitzia", zh: "鶴望" },
  orchid: { en: "Orchid", zh: "蘭華" },
  roselle: { en: "Roselle", zh: "朱槿" },
  linen: { en: "Linen", zh: "亞麻" },
  celadon: { en: "Celadon", zh: "青瓷" },
  vellum: { en: "Vellum", zh: "素箋" },
  espresso: { en: "Espresso", zh: "濃咖" },
  merlot: { en: "Merlot", zh: "酒紅" },
  midnight: { en: "Midnight Blue", zh: "夜藍" },
} satisfies Record<ThemeName, { en: string; zh: string }>;

export function translated(en: string, zh: string): string {
  return language.value === "en" ? en : zh;
}

export function themeLabel(name: ThemeName): string {
  return flowerNames[name][language.value];
}

export function label(key: keyof typeof labels): string {
  return labels[key][language.value];
}

export async function loadLabelLanguage() {
  const general = await commands.general();
  language.value = general.labelLanguage ?? "en";
  return general;
}

export async function setLabelLanguage(value: LabelLanguage) {
  const general = await commands.general();
  await commands.setGeneral({ ...general, labelLanguage: value });
  language.value = value;
}
