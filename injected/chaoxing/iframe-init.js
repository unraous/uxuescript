import { preserveFocusState } from "./focus.js";

/**
 * 按当前 frame 解析地址，由顶层页面执行导航。
 * @param {string} url 目标地址。
 * @returns {void}
 */
const safeNavigate = (url) => {
  if (url.startsWith("javascript:")) return;
  // 平台常在子 frame 中以相对路径调用 window.open，直接交给顶层会按顶层域名解析。
  const target = new URL(url, window.location.href).href;
  if (window === window.top) {
    window.location.href = target;
    return;
  }
  window.top.postMessage({ __uxue_navigate: target }, "*");
};

/**
 * 在顶层窗口接收原框架导航消息。
 * @param {MessageEvent} event 消息事件。
 * @returns {void}
 */
const handleNavigationMessage = (event) => {
  if (event.data?.__uxue_navigate)
    window.location.href = event.data.__uxue_navigate;
};

/**
 * 仅接管指向其他窗口的链接。文档捕获时阻止默认跳转，离线锚点保留原生事件派发。
 * @param {HTMLAnchorElement} link 锚点元素。
 * @param {MouseEvent} [event] 文档捕获的点击事件。
 */
const navigateLink = (link, event) => {
  const href = link.getAttribute("href");
  if (!href || href.startsWith("#") || href.startsWith("javascript:")) return;
  if (!["_blank", "_top", "_parent"].includes(link.target)) return;

  event?.preventDefault();
  event?.stopPropagation();
  safeNavigate(link.href);
};

/** @param {MouseEvent} event 点击事件。 */
const handleLinkClick = (event) => {
  if (!(event.target instanceof Element)) return;
  const link = event.target.closest("a[href]");
  if (link instanceof HTMLAnchorElement) navigateLink(link, event);
};

/**
 * 继教平台会在未插入文档的锚点上直接派发点击，document 捕获不到这些事件。
 * @returns {void}
 */
const installDetachedLinkBridge = () => {
  const anchor = HTMLAnchorElement.prototype;
  const { click, dispatchEvent } = anchor;
  anchor.click = function () {
    if (!this.isConnected) navigateLink(this);
    return click.call(this);
  };

  anchor.dispatchEvent = function (/** @type {Event} */ event) {
    if (event?.type === "click" && !this.isConnected) navigateLink(this);
    return dispatchEvent.call(this, event);
  };
};

/**
 * 安装框架页面适配和顶层导航转发，并应用焦点适配。
 * @returns {void}
 */
export function main() {
  preserveFocusState();
  if (window === window.top)
    window.addEventListener("message", handleNavigationMessage);
  window.open = function (url) {
    if (url && typeof url === "string") {
      safeNavigate(url);
    }
    return window;
  };

  document.addEventListener("click", handleLinkClick, true);
  installDetachedLinkBridge();
}
