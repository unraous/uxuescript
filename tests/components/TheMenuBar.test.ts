import { mount } from "@vue/test-utils";
import { afterEach, expect, it, vi } from "vitest";
import TheMenuBar from "@/components/TheMenuBar.vue";
import { commands } from "@/services/cmds";

vi.mock("@/services/cmds", () => ({
  commands: { close: vi.fn(), minimize: vi.fn() },
}));

afterEach(() => {
  vi.restoreAllMocks();
  vi.clearAllMocks();
});

it.each([
  ["Macintosh", true, ["Close"]],
  ["Windows NT", false, ["Minimize", "Close"]],
  ["X11; Linux", false, ["Minimize", "Close"]],
] as const)("places window controls for %s", async (agent, mac, labels) => {
  vi.spyOn(navigator, "userAgent", "get").mockReturnValue(agent);
  const wrapper = mount(TheMenuBar, { props: { appTitle: "uXueScript" } });
  expect(wrapper.classes("macos")).toBe(mac);
  expect(wrapper.get(".title").text()).toBe("uXueScript");
  const buttons = wrapper.findAll("button");
  expect(buttons.map((button) => button.attributes("aria-label"))).toEqual(labels);
  await buttons[mac ? 0 : 1]!.trigger("click");
  expect(commands.close).toHaveBeenCalledOnce();
  expect(commands.minimize).not.toHaveBeenCalled();
  if (!mac) {
    await buttons[0]!.trigger("click");
    expect(commands.minimize).toHaveBeenCalledOnce();
  }
  wrapper.unmount();
});
