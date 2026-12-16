import { expect, it, vi } from "vitest";
import { error } from "@tauri-apps/plugin-log";
import { installConsoleLogger } from "@/services/logger";

vi.mock("@tauri-apps/plugin-log", () => ({
  error: vi.fn(async () => {}),
  debug: vi.fn(),
  info: vi.fn(),
  trace: vi.fn(),
  warn: vi.fn(),
}));

it("logs the affected WebView and error location without forwarding request data", () => {
  const handlers = new Map<string, EventListener>();
  vi.spyOn(window, "addEventListener").mockImplementation((type, handler) => {
    handlers.set(type, handler as EventListener);
  });
  const original = { ...console };
  vi.spyOn(console, "error").mockImplementation(() => {});
  try {
    installConsoleLogger("main");
    handlers.get("error")!(
      new ErrorEvent("error", {
        filename: "https://example.com/app.js?private=value",
        lineno: 42,
        colno: 8,
        error: new TypeError("private message"),
      }),
    );
    handlers.get("unhandledrejection")!(
      Object.assign(new Event("unhandledrejection"), {
        reason: { body: "private request" },
      }),
    );
    expect(error).toHaveBeenCalledWith(
      "[webview:main] 未捕获异常 TypeError (app.js:42:8)",
    );
    expect(error).toHaveBeenCalledWith(
      "[webview:main] 未处理的 Promise 拒绝 (object)",
    );
    expect(error).toHaveBeenCalledTimes(2);
  } finally {
    Object.assign(console, original);
    vi.restoreAllMocks();
  }
});
