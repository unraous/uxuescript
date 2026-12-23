import { runInNewContext } from "node:vm";
import { expect, vi } from "vitest";
import script from "../../dist/scripts/embedded/frame.js?raw";

/**
 * @param {{window: object, document?: Document, MutationObserver?: typeof MutationObserver}} context
 */
export function runFrameWithErrors(context) {
  // 隔离各 frame 的原型，确保脚本对锚点的改写不会影响其他用例。
  const constructors = {
    EventTarget: class extends EventTarget {},
    HTMLAnchorElement: class extends HTMLAnchorElement {},
  };
  Object.assign(context.window, constructors);
  const error = vi.fn();
  runInNewContext(script, {
    document: document.implementation.createHTMLDocument(),
    URL,
    HTMLVideoElement,
    ...constructors,
    Element,
    console: { ...console, error },
    ...context,
  });
  return error;
}

/** @param {Parameters<typeof runFrameWithErrors>[0]} context */
export function runFrame(context) {
  expect(runFrameWithErrors(context)).not.toHaveBeenCalled();
}
