import { mount } from "@vue/test-utils";
import { expect, it, vi } from "vitest";
import VRollTransition from "@/components/base/VRollTransition.vue";

it("keeps the outgoing text visible and settles on the latest value after rapid changes", async () => {
  vi.useFakeTimers();
  const wrapper = mount(VRollTransition, {
    props: { value: "Course" },
    slots: { default: ({ value }) => String(value) },
  });
  try {
    await wrapper.setProps({ value: "课程" });
    expect(wrapper.text()).toBe("Course");
    // jsdom 不触发 animationend，推进到入场时再切换一次语言。
    await vi.advanceTimersToNextTimerAsync();
    expect(wrapper.text()).toBe("课程");
    await wrapper.setProps({ value: "Course" });
    await vi.runAllTimersAsync();
    expect(wrapper.text()).toBe("Course");
  } finally {
    wrapper.unmount();
    vi.useRealTimers();
  }
});
