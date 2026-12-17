import { runInNewContext } from "node:vm";
import { expect, vi } from "vitest";
import script from "../../dist/scripts/embedded/frame.js?raw";

/**
 * @param {{window: object, document?: Document, MutationObserver?: typeof MutationObserver}} context
 */
export function runFrameWithErrors(context) {
  // 脚本会改写这两个原型。每个 frame 独立创建，且 window 与全局变量共用同一份。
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
