import { gsap } from "gsap";
import { nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import TheChaoxingTabs from "@/components/TheChaoxingTabs.vue";

beforeEach(() => {
  // jsdom has no layout or scrolling.
  HTMLElement.prototype.scrollIntoView = vi.fn();
});

afterEach(() => {
  vi.unstubAllGlobals();
  Reflect.deleteProperty(HTMLElement.prototype, "scrollIntoView");
});

it("keeps rename on the selected tab when switching, closing and adding tabs", async () => {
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
