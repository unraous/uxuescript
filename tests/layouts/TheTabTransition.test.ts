import { mount, type VueWrapper } from "@vue/test-utils";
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

function panelClips(wrapper: VueWrapper) {
  return wrapper
    .findAll<HTMLElement>(".panel")
    .map((panel) => panel.element.style.clipPath);
}

function expectOverlap(clips: string[]) {
  // The two inner edges run in opposite directions and must overlap at both ends.
  const [left, right] = clips.map((clip) =>
    clip.slice("polygon(".length).split(",").map(parseFloat),
  );
  expect(left[0]).toBeGreaterThan(right[1]);
  expect(left[1]).toBeGreaterThan(right[0]);
}

it("holds overlapping panels until the backend requests reveal", () => {
  const wrapper = mount(TheTabTransition);
  receive({ payload: ["cover", "covered"] });
  gsap.ticker.tick();
  advance(1);
  const covered = panelClips(wrapper);
  expectOverlap(covered);
  frame(0);
  expect(emitTo).not.toHaveBeenCalled();
  frame(16);
  expect(emitTo).toHaveBeenCalledWith("chaoxing-mask", "covered");
  receive({ payload: ["reveal", "done"] });
  expect(panelClips(wrapper)).toEqual(covered);
  advance(1);
  frame(32);
  frame(48);
  expect(panelClips(wrapper)).toEqual(["inset(100%)", "inset(100%)"]);
  expect(emitTo).toHaveBeenLastCalledWith("chaoxing-mask", "done");
  wrapper.unmount();
});

it("clears both panels when the backend cancels an unfinished animation", () => {
  const wrapper = mount(TheTabTransition);
  receive({ payload: ["cover", "covered"] });
  gsap.ticker.tick();
  advance(0.5);
  receive({ payload: ["reset", ""] });
  expect(panelClips(wrapper)).toEqual(["inset(100%)", "inset(100%)"]);
  expect(emitTo).not.toHaveBeenCalled();
  wrapper.unmount();
});

it.each([240, 600])(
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
    try {
      expect(panelClips(wrapper)).toEqual(["inset(100%)", "inset(100%)"]);
      tick();
      const moving = panelClips(wrapper);
      expect(moving.every((clip) => clip.startsWith("polygon("))).toBe(true);
      advance(1);
      expectOverlap(panelClips(wrapper));
      expect(panelClips(wrapper)).not.toEqual(moving);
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
