import { runInNewContext } from "node:vm";
import { expect, it, vi } from "vitest";
import script from "../../dist/scripts/embedded/frame.js?raw";

it("reports a failed redirect and still initializes the remaining frame handlers", () => {
  const error = vi.fn();
  const failure = new Error("redirect failed");
  const top = { postMessage: vi.fn() };
  const frame = {
    location: {
      host: "mooc1-2.chaoxing.com",
      origin: "https://mooc1-2.chaoxing.com",
      pathname: "/visit/courses/study",
      href: "https://mooc1-2.chaoxing.com/visit/courses/study",
      protocol: "https:",
      replace() {
        throw failure;
      },
    },
    EventTarget: class extends EventTarget {},
    addEventListener: vi.fn(),
    top,
  };
  const doc = document.implementation.createHTMLDocument();
  doc.body.innerHTML = '<video id="myVideo"></video>';
  runInNewContext(script, {
    window: frame,
    document: doc,
    HTMLVideoElement,
    console: { error },
  });
  expect(error).toHaveBeenCalledExactlyOnceWith(
    "[frame] redirect 初始化失败",
    failure,
  );
  expect(frame).toHaveProperty("open", expect.any(Function));
  expect(top.postMessage).toHaveBeenCalledWith(
    { channel: "uxue-course-list-metadata", kind: "ready" },
    "*",
  );
  doc.dispatchEvent(new Event("DOMContentLoaded"));
  expect(top.postMessage).toHaveBeenCalledWith(
    "uxue-classroom-mute-request",
    "*",
  );
});
