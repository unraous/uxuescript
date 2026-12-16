import { runInNewContext } from "node:vm";
import { expect, vi } from "vitest";
import script from "../../dist/scripts/embedded/frame.js?raw";

/**
 * @param {{window: object, document?: Document, MutationObserver?: typeof MutationObserver}} context
 */
export function runFrame(context) {
  // 每个 frame 都有独立的原型，避免改写测试宿主的 EventTarget。
  Object.assign(context.window, { EventTarget: class extends EventTarget {} });
  const error = vi.fn();
  runInNewContext(script, {
    document: document.implementation.createHTMLDocument(),
    URL,
    HTMLVideoElement,
    HTMLAnchorElement,
    Element,
    console: { ...console, error },
    ...context,
  });
  expect(error).not.toHaveBeenCalled();
}
