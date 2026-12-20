import { mount } from "@vue/test-utils";
import { expect, it, vi } from "vitest";
import TheConfirmation from "@/components/animations/TheConfirmation.vue";

vi.mock("@/services/cmds", () => ({
  commands: { general: async () => ({ labelLanguage: "en" }) },
}));

it.each([
  { readSeconds: null, choice: true },
  { readSeconds: null, choice: false },
  { readSeconds: 5, choice: false },
])("allows choice $choice with readSeconds=$readSeconds", async ({ readSeconds, choice }) => {
  const dialog = mount(TheConfirmation, {
    props: { message: "课程开始", readSeconds },
  });
  const [yes, no] = dialog.findAll("button");
  expect(dialog.find(".countdown").exists()).toBe(readSeconds !== null);
  expect(yes.element.disabled).toBe(readSeconds !== null);
  expect(no.element.disabled).toBe(false);
  expect(dialog.emitted("finished")).toBeUndefined();
  await (choice ? yes : no).trigger("click");
  await vi.waitFor(() => expect(dialog.emitted("finished")).toEqual([[choice]]));
  dialog.unmount();
});
