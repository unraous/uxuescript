import { expect, it, vi } from "vitest";
import { runFrameWithErrors } from "./frame.js";

it("resolves window.open relative URLs in the calling frame before forwarding", () => {
  const postMessage = vi.fn();
  const top = {
    get location() {
      throw new Error("cross-origin");
    },
    postMessage,
  };
  const frame = {
    location: {
      href: "https://mooc1.chaoxing.com/exam-ans/mooc2/exam/exam-list?courseId=1",
    },
    get top() {
      return top;
    },
    addEventListener: vi.fn(),
  };
  expect(runFrameWithErrors({ window: frame })).not.toHaveBeenCalled();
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
  const frame = {
    location: {
      href: "https://mooc1.chaoxing.com/exam-ans/mooc2/exam/exam-list?courseId=1",
    },
    addEventListener: vi.fn(),
  };
  frame.top = frame;
  expect(runFrameWithErrors({ window: frame })).not.toHaveBeenCalled();
  frame.open("/exam-ans/exam/test/examcode/examnotes?examId=1");
  expect(frame.location.href).toBe(
    "https://mooc1.chaoxing.com/exam-ans/exam/test/examcode/examnotes?examId=1",
  );
});
