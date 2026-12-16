import type { commands } from "@/services/cmds";
import { flushPromises, mount } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import TheInfoPanel from "@/components/TheInfoPanel.vue";
import TheCourseDashboard from "@/components/TheCourseDashboard.vue";
import TheThemePanel from "@/components/TheConfigPanel/TheThemePanel.vue";
import { label, loadLabelLanguage, setLabelLanguage } from "@/labels";
import type { CourseProgress, ThemeName } from "@/services/cmds";
import { initializeTheme } from "@/theme";

const mocks = vi.hoisted(() => ({
  listen: vi.fn(),
  emitTo: vi.fn(),
  setTheme: vi.fn<typeof commands.setTheme>(),
  currentTheme: vi.fn<typeof commands.currentTheme>(),
  error: vi.fn(),
  courseProgress: vi.fn<typeof commands.courseProgress>(),
  general: vi.fn<typeof commands.general>(),
  setGeneral: vi.fn<typeof commands.setGeneral>(),
}));
vi.mock("@tauri-apps/api/event", () => ({
  listen: mocks.listen,
  emitTo: mocks.emitTo,
}));
vi.mock("@/services/cmds", () => ({ commands: mocks }));
vi.mock("@/services/errors", () => ({ showError: mocks.error }));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: vi.fn() }));

let statusHandler: () => void;

beforeEach(async () => {
  mocks.general.mockResolvedValue({ labelLanguage: "en" });
  mocks.setGeneral.mockResolvedValue(undefined);
  await loadLabelLanguage();
  vi.useFakeTimers();
  mocks.listen.mockImplementation(async (_name, handler) => {
    statusHandler = handler;
    return vi.fn();
  });
  mocks.emitTo.mockResolvedValue(undefined);
  let theme: ThemeName = "gentian";
  initializeTheme(theme);
  mocks.currentTheme.mockImplementation(async () => theme);
  mocks.setTheme.mockImplementation(async (name) => {
    theme = name;
  });
  mocks.courseProgress.mockResolvedValue({
    state: "loading",
    metadata: { title: "", cover: "" },
    chapter: { title: "", index: 0, completed: 0, total: 0 },
    tab: { index: 0, total: 0 },
    task: { index: 0, category: "" },
  });
});

afterEach(() => vi.useRealTimers());

async function changeLanguage(language: "en" | "zh") {
  await setLabelLanguage(language);
  await flushPromises();
  // The roll animation exits and enters in two successive 240 ms phases.
  await vi.advanceTimersByTimeAsync(500);
}

describe("main interface language", () => {
  it("translates flower names without changing the theme command or palette key", async () => {
    const wrapper = mount(TheThemePanel);
    const flowers = () => wrapper.findAll('[role="radio"]');
    expect(flowers().map((item) => item.text())).toContain("Jade Vine");
    await changeLanguage("zh");
    expect(flowers().map((item) => item.text())).toEqual([
      "青嵐",
      "翠雀",
      "山茶",
      "梔子",
      "金盞",
      "矢車",
      "胭脂",
      "紫藤",
      "墨石",
      "鳶尾",
      "金蕊",
      "碧蘿",
      "蓮華",
      "繡球",
    ]);
    expect(mocks.setTheme).not.toHaveBeenCalled();
    expect(mocks.emitTo).not.toHaveBeenCalled();
    for (const name of ["marigold", "cornflower", "charcoal"]) {
      await wrapper.get(`#theme-option-${name}`).trigger("click");
      await flushPromises();
      expect(mocks.setTheme).toHaveBeenLastCalledWith(name);
      expect(wrapper.get(`#theme-option-${name}`).attributes("aria-checked")).toBe("true");
    }
    await wrapper.get("#theme-option-lotus").trigger("click");
    await flushPromises();
    expect(mocks.setTheme).toHaveBeenLastCalledWith("lotus");
    expect(wrapper.get("#theme-option-lotus").attributes("aria-checked")).toBe(
      "true",
    );
    mocks.setTheme.mockRejectedValueOnce(new Error("failed"));
    await wrapper.get("#theme-option-poppy").trigger("click");
    await flushPromises();
    expect(wrapper.get("#theme-option-lotus").attributes("aria-checked")).toBe(
      "true",
    );
    expect(mocks.error).toHaveBeenCalled();
    wrapper.unmount();
  });

  it("translates only the guide title and preserves its body and links", async () => {
    const wrapper = mount(TheInfoPanel);
    expect(wrapper.get("h1").text()).toBe("User Guide");
    const body = wrapper.get(".guide-content").text();
    const links = wrapper.findAll("a").map((item) => item.attributes("href"));
    await changeLanguage("zh");
    expect(wrapper.get("h1").text()).toBe("使用指南");
    expect(wrapper.get(".guide-content").text()).toBe(body);
    expect(wrapper.findAll("a").map((item) => item.attributes("href"))).toEqual(
      links,
    );
    wrapper.unmount();
  });

  it("ignores progress from the previous tab after switching", async () => {
    const initial = await mocks.courseProgress();
    let finishOld!: (value: CourseProgress) => void;
    mocks.courseProgress.mockReturnValueOnce(
      new Promise((resolve) => { finishOld = resolve; }),
    );
    const wrapper = mount(TheCourseDashboard, { props: { activeTab: "a" } });
    await flushPromises();
    mocks.courseProgress.mockResolvedValueOnce({
      ...initial, metadata: { title: "课程 B", cover: "" },
    });
    await wrapper.setProps({ activeTab: "b" });
    await flushPromises();
    finishOld({ ...initial, metadata: { title: "课程 A", cover: "" } });
    await flushPromises();
    await vi.advanceTimersByTimeAsync(1000);
    expect(wrapper.text()).toContain("课程 B");
    expect(wrapper.text()).not.toContain("课程 A");
    wrapper.unmount();
  });

  it("translates course placeholders and status while preserving titles and ellipsis", async () => {
    const wrapper = mount(TheCourseDashboard);
    await flushPromises();
    expect(wrapper.get(".placeholder-text").text()).toBe(
      label("coursePending"),
    );
    await changeLanguage("zh");
    expect(wrapper.get(".placeholder-text").text()).toBe("课程待加载···");
    expect(wrapper.text()).toContain("章节待加载");
    expect(wrapper.text()).toContain("任务点待加载");
    const progress: CourseProgress = {
      state: "executing",
      metadata: { title: "原始课程名", cover: "" },
      chapter: { title: "原始章节名", index: 0, completed: 0, total: 2 },
      tab: { index: 0, total: 1 },
      task: { index: 0, category: "Video" },
    };
    mocks.courseProgress.mockResolvedValue(progress);
    statusHandler();
    await flushPromises();
    await vi.advanceTimersByTimeAsync(500);
    await changeLanguage("en");
    expect(wrapper.text()).toContain("原始课程名");
    expect(wrapper.text()).toContain("原始章节名");
    expect(wrapper.text()).toContain("Tab 1, task 1: Video");
    mocks.courseProgress.mockResolvedValue({ ...progress, state: "finished" });
    statusHandler();
    await flushPromises();
    await vi.advanceTimersByTimeAsync(500);
    await changeLanguage("zh");
    expect(wrapper.text()).toContain(label("tasksFinished"));
    wrapper.unmount();
  });
});
