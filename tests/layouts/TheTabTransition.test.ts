import { mount } from "@vue/test-utils";
import { gsap } from "gsap";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { emitTo } from "@tauri-apps/api/event";
import TheTabTransition from "@/components/animations/TheTabTransition.vue";

// GSAP captures Date.now when its ticker is imported.
const clock = vi.hoisted(() => {
  const clock = { now: 10000 };
  vi.spyOn(Date, "now").mockImplementation(() => clock.now);
  return clock;
});

let receive: (event: { payload: [string, string] }) => void;
vi.mock("@tauri-apps/api/webview", () => ({
  getCurrentWebview: () => ({
    label: "chaoxing-mask",
    listen: async (_: string, handler: typeof receive) => {
      receive = handler;
      return vi.fn();
    },
  }),
}));
vi.mock("@tauri-apps/api/event", () => ({ emitTo: vi.fn(async () => {}) }));

let frame: FrameRequestCallback;
beforeEach(() => {
  gsap.globalTimeline.pause();
  vi.stubGlobal("matchMedia", () => ({ matches: false }));
  vi.stubGlobal("requestAnimationFrame", (callback: FrameRequestCallback) => {
    frame = callback;
    return 1;
  });
  vi.stubGlobal("cancelAnimationFrame", vi.fn());
});
afterEach(() => {
  vi.unstubAllGlobals();
  vi.clearAllMocks();
  gsap.globalTimeline.resume();
});

function advance(progress: number) {
  const tween = gsap.globalTimeline.getChildren().pop()!;
  tween.progress(progress);
}

it("holds overlapping panels until the backend requests reveal", () => {
  const wrapper = mount(TheTabTransition);
  const clips = () =>
    wrapper
      .findAll(".panel")
      .map(({ element }) => (element as HTMLElement).style.clipPath);
  function checkEdges(x: number, y: number) {
    const [first, second] = clips().map((clip) =>
      clip.slice("polygon(".length).split(",")[0].split(" ").map(parseFloat),
    );
    expect(first[0]).toBeCloseTo(x);
    expect(first[1]).toBe(y);
    expect(second[0]).toBeCloseTo(100 - x);
    expect(second[1]).toBe(100 - y);
  }
  receive({ payload: ["cover", "covered"] });
  gsap.ticker.tick();
  advance(0.1);
  checkEdges(99.02, 0);
  advance(0.5);
  checkEdges(75.5, 0);
  advance(1);
  const covered = clips();
  checkEdges(51, 0);
  frame(0);
  expect(emitTo).not.toHaveBeenCalled();
  frame(16);
  expect(emitTo).toHaveBeenCalledWith("chaoxing-mask", "covered");
  receive({ payload: ["reveal", "done"] });
  expect(clips()).toEqual(covered);
  advance(0.5);
  checkEdges(75.5, 100);
  advance(0.9);
  checkEdges(99.02, 100);
  advance(1);
  frame(32);
  frame(48);
  expect(clips()).toEqual(["inset(100%)", "inset(100%)"]);
  expect(emitTo).toHaveBeenLastCalledWith("chaoxing-mask", "done");
  wrapper.unmount();
});

it("clears both panels when the backend cancels an unfinished animation", () => {
  const wrapper = mount(TheTabTransition);
  receive({ payload: ["cover", "covered"] });
  gsap.ticker.tick();
  advance(0.5);
  receive({ payload: ["reset", ""] });
  for (const panel of wrapper.findAll(".panel")) {
    expect((panel.element as HTMLElement).style.clipPath).toBe("inset(100%)");
  }
  expect(emitTo).not.toHaveBeenCalled();
  wrapper.unmount();
});

it.each([0, 80, 240, 400, 600])(
  "keeps a full cover after a %i ms gap in mask frames",
  (gap) => {
    const wrapper = mount(TheTabTransition);
    gsap.globalTimeline.resume();
    // Keep the ticker awake but withhold frames, as when the mask is hidden.
    const keepAwake = gsap.ticker.add(() => {});
    function tick() {
      clock.now += 16;
      gsap.ticker.tick();
    }
    tick();
    clock.now += gap;
    receive({ payload: ["cover", "covered"] });
    tick();
    const tween = gsap.globalTimeline.getChildren().pop()!;
    try {
      expect(tween.progress()).toBe(0);
      for (let i = 0; i < 24; i++) tick();
      expect(tween.progress()).toBeCloseTo(0.96);
      tick();
      expect(tween.progress()).toBe(1);
    } finally {
      gsap.ticker.remove(keepAwake);
      wrapper.unmount();
    }
  },
);

it("cancels a pending cover before the first ticker update", () => {
  const wrapper = mount(TheTabTransition);
  const before = gsap.globalTimeline.getChildren().length;
  receive({ payload: ["cover", "covered"] });
  receive({ payload: ["reset", ""] });
  gsap.ticker.tick();
  expect(gsap.globalTimeline.getChildren()).toHaveLength(before);
  wrapper.unmount();
});
