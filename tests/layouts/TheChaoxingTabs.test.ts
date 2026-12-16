import { createTabLayout } from "@/components/TheChaoxingTabs/useTabCurtain";
import { gsap } from "gsap";
import { nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { afterEach, expect, it, vi } from "vitest";
import TheChaoxingTabs from "@/components/TheChaoxingTabs.vue";

afterEach(() => {
  vi.unstubAllGlobals();
});

it("keeps rename on the selected tab when switching, closing and adding tabs", async () => {
  vi.stubGlobal("matchMedia", () => ({ matches: true }));
  const tabs = mount(TheChaoxingTabs);
  const rename = '[aria-label^="重命名"]';
  expect(tabs.findAll(rename)).toHaveLength(1);
  await tabs.get('[aria-label="重命名高等数学"]').trigger("click");
  await tabs.get("input").setValue("微积分");
  await tabs.get('[title="学习通首页"]').trigger("click");
  expect(tabs.find("input").exists()).toBe(false);
  expect(tabs.get(rename).attributes("aria-label")).toBe("重命名学习通首页");
  await tabs.get('[aria-label="关闭学习通首页"]').trigger("click");
  expect(tabs.get(rename).attributes("aria-label")).toBe("重命名微积分");
  await tabs.get('[aria-label="新建标签页"]').trigger("click");
  expect(tabs.findAll(rename)).toHaveLength(1);
  expect(tabs.get(rename).attributes("aria-label")).toBe("重命名新标签页 1");
  tabs.unmount();
});

it("locks both actions until the outgoing and incoming animations finish", async () => {
  vi.stubGlobal("matchMedia", () => ({ matches: false }));
  const tabs = mount(TheChaoxingTabs, {
    global: { stubs: { transition: false } },
  });
  const actions = () => tabs.get(".active .actions").element as HTMLElement;
  async function finishAnimation() {
    const [tween] = gsap.getTweensOf(actions());
    tween.progress(1);
    await nextTick();
  }
  await tabs.get('[aria-label="重命名高等数学"]').trigger("click");
  expect(actions().inert).toBe(true);
  expect(tabs.find('[aria-label="保存"]').exists()).toBe(false);
  await finishAnimation();
  expect(tabs.find('[aria-label="保存"]').exists()).toBe(true);
  expect(actions().inert).toBe(true);
  await finishAnimation();
  expect(actions().inert).toBe(false);
  await tabs.get('[aria-label="取消"]').trigger("click");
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
  const tabs = mount(TheChaoxingTabs);
  const add = tabs.get<HTMLButtonElement>(".add");
  for (let i = 3; i < 10; i++) await add.trigger("click");
  expect(add.element.disabled).toBe(true);
  await add.trigger("click");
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
  expect(add.element.disabled).toBe(false);
  tabs.unmount();
});

it("fits the strip throughout each sweep without shrinking the selected tab", () => {
  expect(createTabLayout(5, 0).widthsAt(2)).toEqual([18, 18, 18, 18, 18]);
  for (let n = 6; n <= 10; n++) {
    for (let selected = 0; selected < n; selected++) {
      const { widthsAt } = createTabLayout(n, selected);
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
  const right = createTabLayout(10, 9);
  const left = createTabLayout(10, 0);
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
  const tabs = mount(TheChaoxingTabs);
  for (let i = 3; i < 6; i++) await tabs.get(".add").trigger("click");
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
  const tabs = mount(TheChaoxingTabs, {
    global: { stubs: { "transition-group": false, transition: false } },
  });
  const add = tabs.get(".add");
  const widths = () =>
    tabs
      .findAll<HTMLElement>(".tab-container")
      .map((tab) =>
        parseFloat(tab.element.style.getPropertyValue("--tab-width")),
      );
  for (let i = 3; i < 5; i++) {
    await add.trigger("click");
    advanceLayout(1);
  }
  await add.trigger("click");
  expect(widths()).toEqual([18, 18, 18, 18, 18, 0]);
  advanceLayout(0.5);
  expect(widths()[0]).toBeLessThan(18);
  expect(widths()[0]).toBeGreaterThan(16.08);
  expect(widths()[5]).toBeGreaterThan(0);
  expect(widths()[5]).toBeLessThan(18);
  advanceLayout(1);
  const six = widths();
  await tabs.get('[aria-label="关闭高等数学"]').trigger("click");
  expect(widths()).toEqual(six);
  advanceLayout(0.5);
  const halfway = widths();
  expect(halfway[1]).toBeLessThan(six[1]);
  expect(halfway[1]).toBeGreaterThan(0);
  await add.trigger("click");
  expect(widths()).toEqual([...halfway, 0]);
  advanceLayout(1);
  expect(widths()).toEqual(six);
  await tabs.get('[title="学习通首页"]').trigger("click");
  expect(widths()).toEqual(six);
  advanceLayout(1);
  expect(widths()[0]).toBe(18);
  tabs.unmount();
});

it("retracts in place and resumes from the visible widths on re-entry", async () => {
  vi.stubGlobal("matchMedia", () => ({ matches: false }));
  const quickTo = vi.spyOn(gsap, "quickTo");
  const tabs = mount(TheChaoxingTabs);
  for (let i = 3; i < 10; i++) await tabs.get(".add").trigger("click");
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
