import type { showError } from "@/services/errors";
import type { commands, GeneralConfig } from "@/services/cmds";
import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import TheConfigPanel from "@/components/TheConfigPanel.vue";
import { activeTheme, initializeTheme } from "@/theme";
import TheAPIPanel from "@/components/TheConfigPanel/TheAPIPanel.vue";
import TheGeneralPanel from "@/components/TheConfigPanel/TheGeneralPanel.vue";
import TheCourseConfigPanel from "@/components/TheConfigPanel/TheCourseConfigPanel.vue";
import { label, loadLabelLanguage, setLabelLanguage } from "@/labels";

const mocks = vi.hoisted(() => ({
  emitTo: vi.fn(),
  providers: vi.fn<typeof commands.providers>(),
  switchProvider: vi.fn<typeof commands.switchProvider>(),
  currentProvider: vi.fn<typeof commands.currentProvider>(),
  currentTheme: vi.fn<typeof commands.currentTheme>(),
  logLevel: vi.fn<typeof commands.logLevel>().mockResolvedValue("INFO"),
  setLogLevel: vi.fn<typeof commands.setLogLevel>(),
  confirm: vi.fn<typeof commands.confirm>(),
  factoryReset: vi.fn<typeof commands.factoryReset>(),
  clearWebviewData: vi.fn<typeof commands.clearWebviewData>(),
  general: vi.fn<typeof commands.general>(),
  setGeneral: vi.fn<typeof commands.setGeneral>(),
  options: vi.fn<typeof commands.options>(),
  error: vi.fn<typeof showError>(),
}));
vi.mock("@tauri-apps/api/event", () => ({ emitTo: mocks.emitTo }));
vi.mock("@/services/cmds", () => ({ commands: mocks }));
vi.mock("@/services/errors", () => ({ showError: mocks.error }));

beforeEach(async () => {
  let config: GeneralConfig = { labelLanguage: "en" };
  mocks.general.mockImplementation(async () => ({ ...config }));
  mocks.setGeneral.mockImplementation(async (next) => {
    config = { ...next };
  });
  mocks.providers.mockResolvedValue([]);
  mocks.currentProvider.mockResolvedValue("");
  mocks.options.mockResolvedValue({
    muteWebview: true,
    lockSpeed: null,
    switchingCd: null,
  });
  await loadLabelLanguage();
});

afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

async function openOptions(panel: VueWrapper, name: string) {
  const id = panel.get(`label[aria-label="${name}"]`).attributes("for");
  await panel.get(`[id="${id}"]`).trigger("click");
  return panel.findAll("li button").filter((item) => item.isVisible());
}

describe("General settings", () => {
  it("saves and reloads Skip Countdown without changing other settings", async () => {
    const settings = { labelLanguage: "zh", batchSize: 8 } as const;
    await mocks.setGeneral(settings);
    const selector = "#skip-countdown-toggle";
    const panel = mount(TheGeneralPanel);
    await flushPromises();
    expect(panel.get(selector).attributes("aria-checked")).toBe("false");
    expect(panel.get('label[for="skip-countdown-toggle"]').text()).toBe("跳过读秒");
    await panel.get(selector).trigger("click");
    await flushPromises();
    expect(await mocks.general()).toEqual({ ...settings, skipCountdown: true });
    panel.unmount();

    const reopened = mount(TheGeneralPanel);
    await flushPromises();
    expect(reopened.get(selector).attributes("aria-checked")).toBe("true");
    await reopened.get(selector).trigger("click");
    await flushPromises();
    expect(await mocks.general()).toEqual({ ...settings, skipCountdown: false });
    reopened.unmount();
  });

  it("preserves a legacy log level until the user selects a supported level", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    mocks.logLevel.mockResolvedValueOnce("WARN");
    const panel = mount(TheGeneralPanel);
    await flushPromises();
    await vi.runAllTimersAsync();
    expect(panel.text()).toContain("WARN");
    expect(mocks.setLogLevel).not.toHaveBeenCalled();
    const options = await openOptions(panel, "Log Level");
    expect(options.map((item) => item.text())).not.toContain("WARN");
    await options.find((item) => item.text() === "DEBUG")!.trigger("click");
    await flushPromises();
    expect(mocks.setLogLevel).toHaveBeenCalledWith("DEBUG");
    expect(mocks.setGeneral).not.toHaveBeenCalled();
    panel.unmount();
  });

  const actions = ["clearWebviewData", "factoryReset"] as const;
  it.each(actions)(
    "confirms %s once and blocks both buttons while pending",
    async (action) => {
      const panel = mount(TheGeneralPanel);
      await flushPromises();
      const buttons = actions.map((key) =>
        panel.get<HTMLButtonElement>(`button[aria-label="${label(key)}"]`),
      );
      const button = buttons[actions.indexOf(action)];
      mocks.confirm.mockResolvedValueOnce(false);
      await button.trigger("click");
      await flushPromises();
      expect(mocks[action]).not.toHaveBeenCalled();
      expect(panel.emitted("refresh")).toBeUndefined();
      let finish!: (result: null) => void;
      const pending = new Promise<null>((resolve) => {
        finish = resolve;
      });
      mocks.confirm.mockResolvedValueOnce(true);
      mocks[action].mockReturnValueOnce(pending);
      await button.trigger("click");
      await flushPromises();
      expect(buttons.every((b) => b.element.disabled)).toBe(true);
      await button.trigger("click");
      expect(mocks[action]).toHaveBeenCalledTimes(1);
      finish(null);
      await flushPromises();
      expect(buttons.every((b) => !b.element.disabled)).toBe(true);
      expect(!!panel.emitted("refresh")).toBe(action === "factoryReset");
      panel.unmount();
    },
  );

  it("refreshes hidden settings, language and both masks after factory reset", async () => {
    initializeTheme("iris");
    mocks.currentTheme.mockResolvedValue("gentian");
    mocks.currentProvider.mockResolvedValue("custom");
    mocks.providers.mockResolvedValueOnce([{
      name: "custom",
      protocol: "OpenAIChatCompletions",
      isCustom: true,
      baseUrl: "https://example.invalid",
      apiKey: "example-secret",
      models: [],
      chosenModel: null,
    }]).mockResolvedValue([]);
    await mocks.setGeneral({ labelLanguage: "zh", oldHome: true, batchSize: 8 });
    mocks.confirm.mockResolvedValueOnce(true);
    mocks.factoryReset.mockImplementationOnce(async () => {
      await mocks.setGeneral({ labelLanguage: "en" });
      return null;
    });
    const panel = mount(TheConfigPanel);
    await flushPromises();
    const key = () =>
      panel.get<HTMLInputElement>('input[placeholder="Enter API key"]').element.value;
    expect(key()).not.toBe("");
    expect(panel.get("#old-home-toggle").attributes("aria-checked")).toBe("true");
    await panel.get("#config-tab-3").trigger("click");
    await panel.get('button[aria-label="恢复出厂设置"]').trigger("click");
    await flushPromises();
    expect(panel.attributes("inert")).toBeUndefined();
    expect(panel.get("#config-tab-3").attributes("aria-selected")).toBe("true");
    expect(panel.get("#old-home-toggle").attributes("aria-checked")).toBe("false");
    expect(key()).toBe("");
    expect(panel.get<HTMLInputElement>("#model-batch-size").element.value).toBe("5");
    expect(label("factoryReset")).toBe("Factory Reset");
    expect(activeTheme.value).toBe("gentian");
    for (const mask of ["mask", "chaoxing-mask"]) {
      expect(mocks.emitTo).toHaveBeenCalledWith(mask, "theme-colors-changed", expect.any(Object));
    }
    panel.unmount();
  });

  it("reloads settings even when cleanup fails after the reset", async () => {
    const panel = mount(TheGeneralPanel);
    mocks.confirm.mockResolvedValueOnce(true);
    mocks.factoryReset.mockRejectedValueOnce("cleanup failed");
    await panel.get('button[aria-label="Factory Reset"]').trigger("click");
    await flushPromises();
    expect(mocks.error).toHaveBeenCalledWith(label("resetFailed"), "cleanup failed");
    expect(panel.emitted("refresh")).toHaveLength(1);
    expect(panel.emitted("busy")).toEqual([[true], [false]]);
    panel.unmount();
  });
});

describe("label language", () => {
  it("updates course labels when selecting Chinese in General", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    const general = mount(TheGeneralPanel);
    const course = mount(TheCourseConfigPanel);
    await flushPromises();
    expect(general.find("#model-concurrency, #model-batch-size").exists()).toBe(false);
    expect(general.find("#old-home-toggle").exists()).toBe(false);
    const home = course.get('label[for="old-home-toggle"]');
    expect(home.text()).toBe("Legacy Home");
    const speed = course.get('label[for="playing-speed-input"]');
    expect(speed.text()).toBe("Speed Lock");
    const options = await openOptions(general, "Language");
    await options.find((item) => item.text() === "中文")!.trigger("click");
    await flushPromises();
    expect(mocks.setGeneral).toHaveBeenLastCalledWith({ labelLanguage: "zh" });
    expect(speed.attributes("aria-label")).toBe("锁定倍速");
    await vi.runAllTimersAsync();
    expect(speed.text()).toBe("锁定倍速");
    expect(home.text()).toBe("旧版主页");
    await course.get("#old-home-toggle").trigger("click");
    await flushPromises();
    expect(mocks.setGeneral).toHaveBeenLastCalledWith({
      labelLanguage: "zh",
      oldHome: true,
    });
    general.unmount();
    course.unmount();
  });

  it("keeps global request settings when switching providers", async () => {
    const providers = ["First", "Second"].map((name) => ({
      name,
      protocol: "OpenAIChatCompletions" as const,
      isCustom: true,
      baseUrl: `https://${name}.invalid`,
      apiKey: null,
      models: [],
      chosenModel: null,
    }));
    mocks.providers.mockResolvedValue(providers);
    mocks.currentProvider.mockResolvedValueOnce("First").mockResolvedValue("Second");
    mocks.switchProvider.mockResolvedValue(null);
    const api = mount(TheAPIPanel);
    await flushPromises();
    const concurrency = api.get<HTMLInputElement>("#model-concurrency");
    const batchSize = api.get<HTMLInputElement>("#model-batch-size");
    expect(concurrency.element.value).toBe("10");
    expect(batchSize.element.value).toBe("5");
    await concurrency.setValue("3");
    await flushPromises();
    await batchSize.setValue("7");
    await flushPromises();
    mocks.setGeneral.mockClear();
    const options = await openOptions(api, "Provider");
    await options.find((item) => item.text() === "Second")!.trigger("click");
    await flushPromises();
    expect(mocks.switchProvider).toHaveBeenCalledWith("Second");
    expect(api.get<HTMLInputElement>('input[placeholder^="https"]').element.value)
      .toBe(providers[1].baseUrl);
    expect(concurrency.element.value).toBe("3");
    expect(batchSize.element.value).toBe("7");
    expect(mocks.setGeneral).not.toHaveBeenCalled();
    api.unmount();
  });

  it("keeps request settings when changing language and preserves language when editing settings", async () => {
    let config = {
      labelLanguage: "en" as "en" | "zh",
      concurrency: 3,
      batchSize: 4,
    };
    mocks.general.mockImplementation(async () => ({ ...config }));
    mocks.setGeneral.mockImplementation(async (next) => {
      config = {
        labelLanguage: next.labelLanguage ?? "en",
        concurrency: next.concurrency ?? 10,
        batchSize: next.batchSize ?? 5,
      };
    });
    const api = mount(TheAPIPanel);
    await flushPromises();
    expect(
      api.get<HTMLInputElement>("#model-concurrency").element.value,
    ).toBe("3");
    expect(
      api.get<HTMLInputElement>("#model-batch-size").element.value,
    ).toBe("4");
    const heading = api.get('[role="heading"]');
    expect(heading.attributes("aria-label")).toBe("Global");
    await setLabelLanguage("zh");
    expect(heading.attributes("aria-label")).toBe("全局");
    expect(config).toEqual({
      labelLanguage: "zh",
      concurrency: 3,
      batchSize: 4,
    });
    await api.get("#model-concurrency").setValue("2");
    await flushPromises();
    await api.get("#model-batch-size").setValue("6");
    await flushPromises();
    expect(config).toEqual({
      labelLanguage: "zh",
      concurrency: 2,
      batchSize: 6,
    });
    mocks.setGeneral.mockClear();
    for (const [id, savedValue] of [
      ["model-concurrency", "2"],
      ["model-batch-size", "6"],
    ]) {
      const input = api.get<HTMLInputElement>(`#${id}`);
      for (const value of ["", "0", "4294967296"]) {
        await input.setValue(value);
        await flushPromises();
        expect(input.element.value).toBe(savedValue);
      }
    }
    expect(mocks.setGeneral).not.toHaveBeenCalled();
    expect(mocks.error).toHaveBeenCalled();
    await api.get("#model-concurrency").setValue("4294967295");
    await flushPromises();
    expect(config.concurrency).toBe(4294967295);
    mocks.setGeneral.mockRejectedValueOnce(new Error("failed"));
    await api.get("#model-batch-size").setValue("7");
    await flushPromises();
    expect(
      api.get<HTMLInputElement>("#model-batch-size").element.value,
    ).toBe("6");
    api.unmount();
  });

  it("rejects fractional input before saving or showing an error", async () => {
    const wrapper = mount(TheAPIPanel);
    await flushPromises();
    const input = wrapper.get<HTMLInputElement>("#model-concurrency");
    const previous = input.element.value;
    input.element.value = "1.5";
    await input.trigger("input");
    expect(input.element.value).toBe(previous);
    expect(mocks.setGeneral).not.toHaveBeenCalled();
    expect(mocks.error).not.toHaveBeenCalled();
    wrapper.unmount();
  });

  it("keeps the current language when saving fails", async () => {
    mocks.setGeneral.mockRejectedValueOnce(new Error("failed"));
    await expect(setLabelLanguage("zh")).rejects.toThrow("failed");
    expect(label("provider")).toBe("Provider");
  });
});
