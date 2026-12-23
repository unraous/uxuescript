import { expect, it, vi } from "vitest";
import { runFrame } from "./frame.js";

/**
 * @template {object} T
 * @param {T} frame
 * @param {Document} [doc]
 */
function initialize(frame, doc = document.implementation.createHTMLDocument()) {
  runFrame({ window: frame, document: doc });
  return /** @type {T & { open: typeof window.open, HTMLAnchorElement: typeof HTMLAnchorElement, EventTarget: typeof EventTarget }} */ (
    frame
  );
}

it("resolves window.open relative URLs in the calling frame before forwarding", () => {
  const postMessage = vi.fn();
  const top = {
    get location() {
      throw new Error("cross-origin");
    },
    postMessage,
  };
  const frame = initialize({
    location: {
      href: "https://mooc1.chaoxing.com/exam-ans/mooc2/exam/exam-list?courseId=1",
    },
    get top() {
      return top;
    },
    addEventListener: vi.fn(),
  });
  frame.open("/exam-ans/exam/test/examcode/examnotes?examId=1");
  expect(postMessage).toHaveBeenCalledExactlyOnceWith(
    {
      __uxue_navigate:
        "https://mooc1.chaoxing.com/exam-ans/exam/test/examcode/examnotes?examId=1",
    },
    "*",
  );
});

it("resolves relative top navigation against the current page", () => {
  const frame = initialize({
    location: {
      href: "https://mooc1.chaoxing.com/exam-ans/mooc2/exam/exam-list?courseId=1",
    },
    addEventListener: vi.fn(),
    get top() {
      return this;
    },
  });
  frame.open("/exam-ans/exam/test/examcode/examnotes?examId=1");
  expect(frame.location.href).toBe(
    "https://mooc1.chaoxing.com/exam-ans/exam/test/examcode/examnotes?examId=1",
  );
});

function setupChild() {
  const doc = document.implementation.createHTMLDocument();
  const events = new EventTarget();
  const top = {
    get top() {
      return this;
    },
    addEventListener: events.addEventListener.bind(events),
    location: { href: "https://mooc1.chaoxing.com/home" },
    postMessage: vi.fn(),
  };
  const frame = initialize(
    {
      location: { href: "https://mooc1.chaoxing.com/course/list" },
      top,
      addEventListener: vi.fn(),
    },
    doc,
  );
  const link = doc.createElement("a");
  // 使用沙箱自己的锚点原型，保留真实 DOM 的事件派发和冒泡行为。
  Object.setPrototypeOf(link, frame.HTMLAnchorElement.prototype);
  link.href = "https://mooc2-ans.chaoxing.com/study";
  link.target = "_blank";
  return { doc, frame, top, link, events };
}

it("forwards same-origin navigation to the top listener using the child's directory", () => {
  const { frame, top, events } = setupChild();
  initialize(top);
  frame.open("next?id=1");
  expect(top.location.href).toBe("https://mooc1.chaoxing.com/home");
  expect(top.postMessage).toHaveBeenCalledOnce();
  const [data] = top.postMessage.mock.calls[0];
  events.dispatchEvent(new MessageEvent("message", { data }));
  expect(top.location.href).toBe("https://mooc1.chaoxing.com/course/next?id=1");
});

it("preserves absolute window.open destinations and ignores empty and script URLs", () => {
  const { frame, top } = setupChild();
  const url = "https://mooc2-ans.chaoxing.com/study?id=1#chapter";
  frame.open("");
  frame.open("javascript:void(0)");
  expect(frame.open(url)).toBe(frame);
  expect(top.postMessage).toHaveBeenCalledExactlyOnceWith(
    { __uxue_navigate: url },
    "*",
  );
});

it("leaves non-anchor event dispatch untouched", () => {
  const { frame } = setupChild();
  expect(frame.EventTarget.prototype.dispatchEvent).toBe(
    EventTarget.prototype.dispatchEvent,
  );
});

it.each(["connected", "click", "dispatchEvent"])(
  "forwards a %s anchor once and preserves native event handling",
  (mode) => {
    const { doc, top, link } = setupChild();
    const listener = vi.fn((event) => event.preventDefault());
    link.addEventListener("click", listener);
    if (mode === "connected") {
      doc.body.append(link);
      link.target = "_parent";
      const child = link.appendChild(doc.createElement("span"));
      child.click();
      expect(listener).not.toHaveBeenCalled();
    } else if (mode === "click") {
      link.click();
      expect(listener).toHaveBeenCalledOnce();
    } else {
      link.target = "_top";
      expect(
        link.dispatchEvent(new MouseEvent("click", { cancelable: true })),
      ).toBe(false);
      expect(listener).toHaveBeenCalledOnce();
    }
    expect(top.postMessage).toHaveBeenCalledExactlyOnceWith(
      { __uxue_navigate: link.href },
      "*",
    );
  },
);

it.each(["connected", "detached"])(
  "ignores ordinary and non-navigation links on %s anchors",
  (mode) => {
    const { doc, top, link } = setupChild();
    if (mode === "connected") doc.body.append(link);
    const listener = vi.fn((event) => event.preventDefault());
    link.addEventListener("click", listener);
    link.dispatchEvent(new Event("mouseover"));
    for (const href of ["", "#section", "javascript:void(0)"]) {
      link.href = href;
      link.click();
    }
    link.target = "_self";
    link.href = "https://mooc1.chaoxing.com/";
    link.click();
    expect(listener).toHaveBeenCalledTimes(4);
    expect(top.postMessage).not.toHaveBeenCalled();
  },
);
