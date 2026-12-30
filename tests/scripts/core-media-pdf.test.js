import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { config } from "@injected/chaoxing/runtime.js";
import { handleVideo } from "@injected/chaoxing/course/chapter/tasks/video.js";
import { handlePDF } from "@injected/chaoxing/course/chapter/tasks/pdf.js";

/** @type {typeof config.debugTaskTypes} */
let originalDebug;
/** @type {boolean} */
let originalMute;
/** @type {number | null} */
let originalSpeed;

beforeEach(() => {
  originalDebug = [...config.debugTaskTypes];
  originalMute = config.muteVideo;
  originalSpeed = config.lockSpeed;
  config.debugTaskTypes = [];
  config.muteVideo = false;
  config.lockSpeed = null;
});

afterEach(() => {
  config.debugTaskTypes = originalDebug;
  config.muteVideo = originalMute;
  config.lockSpeed = originalSpeed;
  vi.restoreAllMocks();
  vi.useRealTimers();
});

describe("video startup resilience", () => {
  it("does not re-click launch button while buffering and tolerates >5s startup", async () => {
    vi.useFakeTimers();
    const doc = document.implementation.createHTMLDocument();
    doc.body.innerHTML = `
      <button class="vjs-big-play-button"></button>
      <video></video>
      <div class="ans-timelineobjects"></div>`;
    const launchBtn = doc.querySelector(".vjs-big-play-button");
    const videoEl = /** @type {HTMLVideoElement} */ (
      doc.querySelector("video")
    );
    let paused = true;
    let currentTime = 0;
    Object.defineProperty(videoEl, "paused", { get: () => paused });
    Object.defineProperty(videoEl, "currentTime", { get: () => currentTime });
    const clickSpy = vi.fn(() => {
      paused = false;
    });
    launchBtn.addEventListener("click", clickSpy);

    const run = handleVideo(doc, document.createElement("div"));
    await vi.advanceTimersByTimeAsync(6000);
    expect(clickSpy).toHaveBeenCalledOnce();

    currentTime = 0.5;
    await vi.advanceTimersByTimeAsync(500);
    await run;
    expect(clickSpy).toHaveBeenCalledOnce();
  });

  it("falls back to video.play() when clicking launch button leaves video paused", async () => {
    vi.useFakeTimers();
    const doc = document.implementation.createHTMLDocument();
    doc.body.innerHTML = `
      <button class="vjs-big-play-button"></button>
      <video></video>
      <div class="ans-timelineobjects"></div>`;
    const videoEl = /** @type {HTMLVideoElement} */ (
      doc.querySelector("video")
    );
    let paused = true;
    let currentTime = 0;
    Object.defineProperty(videoEl, "paused", { get: () => paused });
    Object.defineProperty(videoEl, "currentTime", { get: () => currentTime });
    const playSpy = vi.fn(() => {
      paused = false;
      currentTime = 1;
      return Promise.resolve();
    });
    videoEl.play = playSpy;

    const run = handleVideo(doc, document.createElement("div"));
    await vi.advanceTimersByTimeAsync(250);
    expect(playSpy).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1250);
    await run;
    expect(playSpy).toHaveBeenCalledOnce();
  });

  it("returns immediately without waiting on timeline when task finishes during video startup", async () => {
    vi.useFakeTimers();
    const doc = document.implementation.createHTMLDocument();
    // 故意不放 .ans-timelineobjects，验证提前完成时直接返回而不阻塞或报错。
    doc.body.innerHTML = `
      <button class="vjs-big-play-button"></button>
      <video></video>`;
    const videoEl = /** @type {HTMLVideoElement} */ (
      doc.querySelector("video")
    );
    Object.defineProperty(videoEl, "paused", { get: () => true });
    Object.defineProperty(videoEl, "currentTime", { get: () => 0 });
    const container = document.createElement("div");
    container.classList.add("ans-job-finished");

    await handleVideo(doc, container);
  });
});

describe("PDF scroll completion", () => {
  it("completes immediately once the task container gains ans-job-finished even if scrollHeight keeps growing", async () => {
    vi.useFakeTimers();
    const taskDoc = document.implementation.createHTMLDocument();
    taskDoc.body.innerHTML = '<iframe id="panView"></iframe>';
    const pdfDoc = document.implementation.createHTMLDocument();
    pdfDoc.body.innerHTML = "<div>page</div>";
    Object.defineProperty(
      taskDoc.querySelector("#panView"),
      "contentDocument",
      {
        value: pdfDoc,
      },
    );

    const container = document.createElement("div");
    let scrollHeight = 2000;
    Object.defineProperty(pdfDoc.documentElement, "clientHeight", {
      value: 600,
    });
    Object.defineProperty(pdfDoc.documentElement, "scrollHeight", {
      get: () => scrollHeight,
    });
    Object.defineProperty(pdfDoc.documentElement, "scrollTop", {
      value: 0,
      writable: true,
    });
    pdfDoc.documentElement.scrollTo = vi.fn(() => {
      scrollHeight += 1000;
      container.classList.add("ans-job-finished");
    });

    const run = handlePDF(taskDoc, container);
    await vi.advanceTimersByTimeAsync(1000);
    await run;
    expect(pdfDoc.documentElement.scrollTo).toHaveBeenCalledOnce();
  });

  it("switches to instant scroll after initial smooth attempts and honors 40px bottom tolerance", async () => {
    vi.useFakeTimers();
    const taskDoc = document.implementation.createHTMLDocument();
    taskDoc.body.innerHTML = '<iframe id="panView"></iframe>';
    const pdfDoc = document.implementation.createHTMLDocument();
    pdfDoc.body.innerHTML = "<div>page</div>";
    Object.defineProperty(
      taskDoc.querySelector("#panView"),
      "contentDocument",
      {
        value: pdfDoc,
      },
    );

    let scrollTop = 0;
    /** @type {(ScrollBehavior | undefined)[]} */
    const behaviors = [];
    Object.defineProperty(pdfDoc.documentElement, "clientHeight", {
      value: 600,
    });
    Object.defineProperty(pdfDoc.documentElement, "scrollHeight", {
      value: 3000,
    });
    Object.defineProperty(pdfDoc.documentElement, "scrollTop", {
      get: () => scrollTop,
    });
    pdfDoc.documentElement.scrollTo = vi.fn(
      /** @param {ScrollToOptions | number} [options] */ (options) => {
        if (typeof options === "object" && options) {
          behaviors.push(options.behavior);
          if (options.behavior === "auto") {
            scrollTop = 2365;
          }
        }
      },
    );

    const run = handlePDF(taskDoc, document.createElement("div"));
    await vi.advanceTimersByTimeAsync(4000);
    await run;
    expect(behaviors).toEqual(["smooth", "smooth", "auto"]);
  });
});
