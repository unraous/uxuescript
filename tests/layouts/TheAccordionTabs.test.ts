import { createAccordionLayout } from "@/components/TheAccordionTabs/useAccordionTabs";
import { gsap } from "gsap";
import { nextTick } from "vue";
import { flushPromises, mount } from "@vue/test-utils";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import TheAccordionTabs from "@/components/TheAccordionTabs.vue";

import {
  commands,
  type NavigationState,
  type CourseTabs,
} from "@/services/cmds";
import { showError } from "@/services/errors";

let notify: (event: { payload: [string, NavigationState] }) => void;
let notifyTabs: (event: { payload: CourseTabs }) => void;
vi.mock("@tauri-apps/api/event", () => ({
  listen: async (name: string, handler: typeof notify & typeof notifyTabs) => {
    if (name === "course-tabs-changed") notifyTabs = handler;
    if (name === "navigation-update") notify = handler;
    return vi.fn();
  },
}));
const emptyNavigation = { url: null, canGoBack: false, canGoForward: false };

vi.mock("@/services/cmds", () => ({
  commands: {
    courseTabs: vi.fn(),
    openTab: vi.fn(),
    closeTab: vi.fn(),
    confirm: vi.fn(),
    selectTab: vi.fn(),
    renameTab: vi.fn(),
  },
}));
vi.mock("@/services/errors", () => ({ showError: vi.fn() }));

beforeEach(() => {
  // IPC awaits may cross a frame. Advance GSAP explicitly in animation tests.
  gsap.globalTimeline.pause();
  const state: CourseTabs = {
    items: ["学习通首页", "高等数学", "大学英语"].map((name, i) => ({
      name,
      id: String(i),
    })),
    active: "1",
    canOpen: true,
    navigation: emptyNavigation,
  };
  let serial = 3;
  function snapshot() {
    state.canOpen = state.items.length < 10;
    return Promise.resolve(structuredClone(state));
  }
  vi.mocked(commands.courseTabs).mockImplementation(snapshot);
  vi.mocked(commands.confirm).mockResolvedValue(true);
  vi.mocked(commands.openTab).mockImplementation((name) => {
    state.active = String(serial++);
    state.items.push({ name, id: state.active });
    return snapshot();
  });
  vi.mocked(commands.selectTab).mockImplementation((id) => {
    state.active = id;
    return snapshot();
  });
  vi.mocked(commands.renameTab).mockImplementation((id, name) => {
    state.items.find((tab) => tab.id === id)!.name = name;
    return snapshot();
  });
  vi.mocked(commands.closeTab).mockImplementation((id) => {
    const i = state.items.findIndex((tab) => tab.id === id);
    state.items.splice(i, 1);
    if (state.active === id)
      state.active = (state.items[i] ?? state.items[i - 1]).id;
    return snapshot();
  });
});

afterEach(() => {
  gsap.globalTimeline.resume();
  vi.clearAllMocks();
  vi.unstubAllGlobals();
});

it("uses the first available account number without renaming saved entries", async () => {
  vi.stubGlobal("matchMedia", () => ({ matches: true }));
  await commands.renameTab("1", "账号 1");
  await commands.renameTab("2", "账号 3");
  vi.mocked(commands.renameTab).mockClear();
  const tabs = mount(TheAccordionTabs);
  await flushPromises();
  await tabs.get('[aria-label="添加账号"]').trigger("click");
  await flushPromises();
  expect(commands.openTab).toHaveBeenCalledWith("账号 2");
  expect(commands.renameTab).not.toHaveBeenCalled();
  expect(tabs.get(".active .name").text()).toBe("账号 2");
  tabs.unmount();
});

it("respects the backend limits and hides close on the last tab", async () => {
  vi.stubGlobal("matchMedia", () => ({ matches: true }));
  vi.mocked(commands.courseTabs).mockResolvedValueOnce({
    items: [{ id: "saved", name: "课程" }],
    active: "saved",
    canOpen: false,
    navigation: emptyNavigation,
  });
  const tabs = mount(TheAccordionTabs);
  await flushPromises();
  expect(tabs.get<HTMLButtonElement>(".add").element.disabled).toBe(true);
  expect(tabs.find('[aria-label="关闭课程"]').exists()).toBe(false);
  expect(tabs.emitted("activeChange")).toEqual([["saved"]]);
  tabs.unmount();
});

it.each(["高等数学", "大学英语"])(
  "keeps %s and the current selection when deletion is cancelled",
  async (name) => {
    vi.stubGlobal("matchMedia", () => ({ matches: true }));
    const tabs = mount(TheAccordionTabs);
    await flushPromises();
    vi.mocked(commands.confirm).mockResolvedValueOnce(false);
    await tabs.get(`[aria-label="关闭${name}"]`).trigger("click");
    await flushPromises();
    expect(commands.confirm).toHaveBeenCalledWith(
      expect.stringContaining(`「${name}」`),
      {
        title: "确认删除标签页？",
        readSeconds: null,
        confirmLabel: "确认删除",
        cancelLabel: "取消",
      },
    );
    expect(commands.closeTab).not.toHaveBeenCalled();
    expect(tabs.emitted("activeChange")).toEqual([["1"]]);
    expect(tabs.findAll(".tab-container")).toHaveLength(3);
    tabs.unmount();
  },
);

it("waits for confirmation before closing the named background tab", async () => {
  vi.stubGlobal("matchMedia", () => ({ matches: true }));
  const tabs = mount(TheAccordionTabs);
  await flushPromises();
  let answer!: (choice: boolean) => void;
  vi.mocked(commands.confirm).mockReturnValueOnce(
    new Promise((resolve) => {
      answer = resolve;
    }),
  );
  await tabs.get('[aria-label="关闭大学英语"]').trigger("click");
  await flushPromises();
  expect(commands.closeTab).not.toHaveBeenCalled();
  answer(true);
  await flushPromises();
  expect(commands.closeTab).toHaveBeenCalledWith("2");
  expect(tabs.emitted("activeChange")).toEqual([["1"]]);
  tabs.unmount();
});

it.each([
  ["open", ".add", "3", "账号 1"],
  ["select", '[title="学习通首页"]', "0", "学习通首页"],
  ["close", '[aria-label="关闭高等数学"]', "2", "大学英语"],
] as const)(
  "focuses on %s before reveal finishes and emits once",
  async (action, selector, active, name) => {
    vi.stubGlobal("matchMedia", () => ({ matches: true }));
    const tabs = mount(TheAccordionTabs);
    await flushPromises();
    const snapshot = await commands.courseTabs();
    let finish!: (result: CourseTabs) => void;
    const pending = new Promise<CourseTabs>((resolve) => {
      finish = resolve;
    });
    const opening = action === "open";
    const command = commands[`${action}Tab`];
    vi.mocked(command).mockReturnValueOnce(pending);
    await tabs.get(selector).trigger("click");
    await flushPromises();
    expect(command).toHaveBeenCalledOnce();
    if (opening) {
      snapshot.items.push({ id: "3", name: "账号 1" });
      notifyTabs({ payload: snapshot });
      await nextTick();
      expect(tabs.get('[title="账号 1"]').attributes("aria-pressed")).toBe(
        "false",
      );
    }
    expect(tabs.get(".active .name").text()).toBe("高等数学");
    const selected = { ...snapshot, active };
    notifyTabs({ payload: selected });
    await nextTick();
    expect(tabs.get(".active .name").text()).toBe(name);
    expect(tabs.emitted("activeChange")).toEqual([["1"], [active]]);
    finish(
      action === "close"
        ? { ...selected, items: selected.items.filter((tab) => tab.id !== "1") }
        : selected,
    );
    await flushPromises();
    expect(tabs.emitted("activeChange")).toEqual([["1"], [active]]);
    expect(tabs.emitted("navigation")).toHaveLength(2);
    tabs.unmount();
  },
);

it("applies early page loads after selection and ignores late updates from the old tab", async () => {
  vi.stubGlobal("matchMedia", () => ({ matches: true }));
  const tabs = mount(TheAccordionTabs);
  await flushPromises();
  const loaded = {
    url: "https://example.com/course",
    canGoBack: true,
    canGoForward: false,
  };
  const select = vi.mocked(commands.selectTab).getMockImplementation()!;
  vi.mocked(commands.selectTab).mockImplementationOnce((id) => {
    notify({ payload: [id, loaded] });
    return select(id);
  });
  await tabs.get('[title="学习通首页"]').trigger("click");
  await flushPromises();
  notify({ payload: ["1", emptyNavigation] });
  await flushPromises();
  expect(tabs.emitted("navigation")).toEqual([
    [emptyNavigation],
    [emptyNavigation],
    [loaded],
  ]);
  tabs.unmount();
});

it("keeps the current selection when switching fails", async () => {
  vi.stubGlobal("matchMedia", () => ({ matches: true }));
  const tabs = mount(TheAccordionTabs);
  await flushPromises();
  vi.mocked(commands.selectTab).mockRejectedValueOnce("failed");
  await tabs.get('[title="学习通首页"]').trigger("click");
  await flushPromises();
  expect(showError).toHaveBeenCalledWith("更新标签页失败", "failed");
  expect(tabs.get(".active .name").text()).toBe("高等数学");
  expect(tabs.emitted("activeChange")).toEqual([["1"]]);
  tabs.unmount();
});

it("saves once on focusout and discards cancelled edits without logging names", async () => {
  vi.stubGlobal("matchMedia", () => ({ matches: true }));
  const debug = vi.spyOn(console, "debug").mockImplementation(() => {});
  const tabs = mount(TheAccordionTabs);
  await flushPromises();
  try {
    await tabs.get('[aria-label="重命名高等数学"]').trigger("click");
    await tabs.get("input").setValue("  私有课程  ");
    await tabs.get("input").trigger("focusout");
    await flushPromises();
    expect(commands.renameTab).toHaveBeenCalledWith("1", "私有课程");
    expect(debug).toHaveBeenCalledWith("[tabs] [1] 重命名（失焦）", "提交修改");
    await tabs.get('[aria-label="重命名私有课程"]').trigger("click");
    await tabs.get("input").setValue("取消的名称");
    await tabs.get("input").trigger("keydown", { key: "Escape" });
    await flushPromises();
    expect(commands.renameTab).toHaveBeenCalledTimes(1);
    expect(debug).toHaveBeenCalledWith("[tabs] [1] 重命名（Esc）", "已取消");
    expect(debug.mock.calls.flat().join(" ")).not.toMatch(
      /私有课程|取消的名称/,
    );
  } finally {
    tabs.unmount();
    debug.mockRestore();
  }
});

it("keeps rename on the selected tab when switching, closing and adding tabs", async () => {
  vi.stubGlobal("matchMedia", () => ({ matches: true }));
  const tabs = mount(TheAccordionTabs);
  await flushPromises();
  const rename = '[aria-label^="重命名"]';
  expect(tabs.findAll(rename)).toHaveLength(1);
  await tabs.get('[aria-label="重命名高等数学"]').trigger("click");
  await flushPromises();
  await tabs.get("input").setValue("微积分");
  await tabs.get('[title="学习通首页"]').trigger("click");
  await flushPromises();
  expect(tabs.find("input").exists()).toBe(false);
  expect(tabs.get(rename).attributes("aria-label")).toBe("重命名学习通首页");
  await tabs.get('[aria-label="关闭学习通首页"]').trigger("click");
  await flushPromises();
  expect(tabs.get(rename).attributes("aria-label")).toBe("重命名微积分");
  await tabs.get('[aria-label="添加账号"]').trigger("click");
  await flushPromises();
  expect(tabs.findAll(rename)).toHaveLength(1);
  expect(tabs.get(rename).attributes("aria-label")).toBe("重命名账号 1");
  tabs.unmount();
});

it("locks both actions until the outgoing and incoming animations finish", async () => {
  vi.stubGlobal("matchMedia", () => ({ matches: false }));
  const tabs = mount(TheAccordionTabs, {
    global: { stubs: { transition: false } },
  });
  await flushPromises();
  const actions = () => tabs.get(".active .actions").element as HTMLElement;
  async function finishAnimation() {
    const [tween] = gsap.getTweensOf(actions());
    tween.progress(1);
    await nextTick();
  }
  await tabs.get('[aria-label="重命名高等数学"]').trigger("click");
  await flushPromises();
  expect(actions().inert).toBe(true);
  expect(tabs.find('[aria-label="保存"]').exists()).toBe(false);
  await finishAnimation();
  expect(tabs.find('[aria-label="保存"]').exists()).toBe(true);
  expect(actions().inert).toBe(true);
  await finishAnimation();
  expect(actions().inert).toBe(false);
  await tabs.get('[aria-label="取消"]').trigger("click");
  await flushPromises();
  expect(actions().inert).toBe(true);
  await finishAnimation();
  expect(actions().inert).toBe(true);
  await finishAnimation();
  expect(actions().inert).toBe(false);
  expect(tabs.find('[aria-label="重命名高等数学"]').exists()).toBe(true);
  tabs.unmount();
});

it("caps tabs at ten and expands the pointed tab without shrinking the selection", async () => {
  vi.stubGlobal("matchMedia", () => ({ matches: true }));
  const tabs = mount(TheAccordionTabs);
  await flushPromises();
  const add = tabs.get<HTMLButtonElement>(".add");
  for (let i = 3; i < 10; i++) await add.trigger("click");
  await flushPromises();
  expect(add.element.disabled).toBe(true);
  await add.trigger("click");
  await flushPromises();
  const items = tabs.findAll<HTMLElement>(".tab-container");
  expect(items).toHaveLength(10);
  const strip = tabs.get<HTMLElement>(".strip").element;
  vi.spyOn(strip, "getBoundingClientRect").mockReturnValue(
    new DOMRect(100, 0, 1000, 30),
  );
  const width = (index: number) =>
    parseFloat(items[index].element.style.getPropertyValue("--tab-width"));
  strip.dispatchEvent(new PointerEvent("pointermove", { clientX: 450 }));
  expect(width(3)).toBeGreaterThan(width(2));
  expect(width(9)).toBe(18);
  expect(width(0)).toBeLessThan(width(2));
  const expanded = width(3);
  strip.dispatchEvent(new WheelEvent("wheel", { deltaY: 1, deltaMode: 1 }));
  expect(width(3)).toBe(expanded);
  strip.dispatchEvent(new PointerEvent("pointerleave"));
  expect(width(3)).toBeLessThan(expanded);
  expect(width(9)).toBe(18);
  await tabs.get('[aria-label="关闭学习通首页"]').trigger("click");
  await flushPromises();
  expect(add.element.disabled).toBe(false);
  tabs.unmount();
});

it("fits the strip throughout each sweep without shrinking the selected tab", () => {
  expect(createAccordionLayout(5, 0).widthsAt(2)).toEqual([18, 18, 18, 18, 18]);
  for (let n = 6; n <= 10; n++) {
    for (let selected = 0; selected < n; selected++) {
      const { widthsAt } = createAccordionLayout(n, selected);
      for (let marker = 0; marker <= n - 1; marker += 0.25) {
        const widths = widthsAt(marker);
        expect(widths[selected]).toBe(18);
        if (Number.isInteger(marker)) expect(widths[marker]).toBe(18);
        expect(Math.max(...widths)).toBe(18);
        expect(Math.min(...widths)).toBeGreaterThanOrEqual(6.5);
        expect(widths.reduce((a, b) => a + b)).toBeCloseTo(100, 6);
      }
    }
  }
});

it("keeps distant neighbours stable while the marker crosses tab edges", () => {
  const right = createAccordionLayout(10, 9);
  const left = createAccordionLayout(10, 0);
  const baseline = right.widthsAt(0)[8];
  for (let step = 0; step <= 120; step++) {
    const position = step / 20;
    expect(right.widthsAt(position)[8]).toBe(baseline);
    expect(left.widthsAt(9 - position)[1]).toBe(baseline);
  }
  const halfway = right.widthsAt(2.5);
  expect(halfway[2]).toBe(halfway[3]);
  expect(halfway[2]).toBeLessThan(18);
});

function advanceLayout(progress: number) {
  const tween = gsap.globalTimeline
    .getChildren()
    .find((animation) => animation.vars.progress === 1);
  expect(tween).toBeDefined();
  tween!.progress(progress);
}

it("retargets the same GSAP tween when the pointer reverses", async () => {
  vi.stubGlobal("matchMedia", () => ({ matches: false }));
  const quickTo = vi.spyOn(gsap, "quickTo");
  const tabs = mount(TheAccordionTabs);
  await flushPromises();
  for (let i = 3; i < 6; i++) await tabs.get(".add").trigger("click");
  await flushPromises();
  const strip = tabs.get<HTMLElement>(".strip").element;
  vi.spyOn(strip, "getBoundingClientRect").mockReturnValue(
    new DOMRect(0, 0, 900, 30),
  );
  advanceLayout(1);
  const { tween } = quickTo.mock.results[0].value;
  function move(clientX: number) {
    strip.dispatchEvent(new PointerEvent("pointermove", { clientX }));
  }
  move(100);
  tween.progress(0.5);
  move(750);
  move(20);
  tween.progress(1);
  expect(quickTo).toHaveBeenCalledTimes(1);
  expect(
    tabs
      .get<HTMLElement>(".tab-container")
      .element.style.getPropertyValue("--tab-width"),
  ).toBe("18cqw");
  tabs.unmount();
  quickTo.mockRestore();
});

it("resizes the whole strip from the visible frame when adding during a close", async () => {
  vi.stubGlobal("matchMedia", () => ({ matches: false }));
  const tabs = mount(TheAccordionTabs, {
    global: { stubs: { "transition-group": false, transition: false } },
  });
  await flushPromises();
  const add = tabs.get(".add");
  const widths = () =>
    tabs
      .findAll<HTMLElement>(".tab-container")
      .map((tab) =>
        parseFloat(tab.element.style.getPropertyValue("--tab-width")),
      );
  for (let i = 3; i < 5; i++) {
    await add.trigger("click");
    await flushPromises();
    advanceLayout(1);
  }
  await add.trigger("click");
  await flushPromises();
  expect(widths()).toEqual([18, 18, 18, 18, 18, 0]);
  advanceLayout(0.5);
  expect(widths()[0]).toBeLessThan(18);
  expect(widths()[0]).toBeGreaterThan(16.08);
  expect(widths()[5]).toBeGreaterThan(0);
  expect(widths()[5]).toBeLessThan(18);
  advanceLayout(1);
  const six = widths();
  await tabs.get('[aria-label="关闭高等数学"]').trigger("click");
  await flushPromises();
  expect(widths()).toEqual(six);
  advanceLayout(0.5);
  const halfway = widths();
  expect(halfway[1]).toBeLessThan(six[1]);
  expect(halfway[1]).toBeGreaterThan(0);
  await add.trigger("click");
  await flushPromises();
  expect(widths()).toEqual([...halfway, 0]);
  advanceLayout(1);
  expect(widths()).toEqual(six);
  await tabs.get('[title="学习通首页"]').trigger("click");
  await flushPromises();
  expect(widths()).toEqual(six);
  advanceLayout(1);
  expect(widths()[0]).toBe(18);
  tabs.unmount();
});

it("retracts in place and resumes from the visible widths on re-entry", async () => {
  vi.stubGlobal("matchMedia", () => ({ matches: false }));
  const quickTo = vi.spyOn(gsap, "quickTo");
  const tabs = mount(TheAccordionTabs);
  await flushPromises();
  for (let i = 3; i < 10; i++) await tabs.get(".add").trigger("click");
  await flushPromises();
  advanceLayout(1);
  const strip = tabs.get<HTMLElement>(".strip").element;
  vi.spyOn(strip, "getBoundingClientRect").mockReturnValue(
    new DOMRect(0, 0, 1000, 30),
  );
  const widths = () =>
    tabs
      .findAll<HTMLElement>(".tab-container")
      .map((tab) =>
        parseFloat(tab.element.style.getPropertyValue("--tab-width")),
      );
  const rest = widths();
  strip.dispatchEvent(new PointerEvent("pointermove", { clientX: 10 }));
  const { tween } = quickTo.mock.results[quickTo.mock.results.length - 1].value;
  tween.progress(1);
  const expanded = widths();
  expect(expanded[0]).toBe(18);
  strip.dispatchEvent(new PointerEvent("pointerleave"));
  expect(widths()).toEqual(expanded);
  for (const progress of [0.1, 0.25, 0.5]) {
    advanceLayout(progress);
    widths().forEach((width, i) => {
      expect(width).toBeGreaterThanOrEqual(Math.min(rest[i], expanded[i]));
      expect(width).toBeLessThanOrEqual(Math.max(rest[i], expanded[i]));
    });
  }
  const halfway = widths();
  strip.dispatchEvent(new PointerEvent("pointermove", { clientX: 500 }));
  expect(widths()).toEqual(halfway);
  advanceLayout(1);
  strip.dispatchEvent(new PointerEvent("pointerleave"));
  advanceLayout(1);
  expect(widths()).toEqual(rest);
  tabs.unmount();
  quickTo.mockRestore();
});
