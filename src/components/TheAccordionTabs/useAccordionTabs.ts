import { gsap } from "gsap";
import { type Ref, watchPostEffect } from "vue";

const fullWidth = 18;

// Each focus has a fixed budget for its neighbours. Moving the pointer
// across distant tabs cannot take width from the selected tab's neighbours.
function profile(count: number, selected: number, pointed: number) {
  const peaks = selected === pointed ? [selected] : [selected, pointed];
  const free = count - peaks.length;
  const minimum = 9.5 - Math.max(0, count - 7);
  const average = (100 - peaks.length * fullWidth) / free;
  // Even if both peaks share a neighbour, it must fit below full width.
  const bonus =
    Math.min((average - minimum) * free, fullWidth - average) / peaks.length;
  const widths = Array<number>(count).fill(
    average - (bonus * peaks.length) / free,
  );
  for (const peak of peaks) {
    widths[peak] = fullWidth;
    const neighbours = [peak - 1, peak + 1].filter(
      (i) => i >= 0 && i < count && !peaks.includes(i),
    );
    // Adjacent peaks at the end share the next available neighbour.
    if (!neighbours.length) neighbours.push(peak === 0 ? 2 : count - 3);
    for (const i of neighbours) widths[i] += bonus / neighbours.length;
  }
  return widths;
}

export function createAccordionLayout(count: number, selected: number) {
  if (count * fullWidth <= 100) {
    const widths = Array<number>(count).fill(fullWidth);
    return { widthsAt: () => widths, positionAt: () => selected };
  }

  const profiles = Array.from({ length: count }, (_, i) =>
    profile(count, selected, i),
  );

  function widthsAt(position: number) {
    const left = Math.floor(position);
    const t = position - left;
    if (!t) return profiles[left];
    const right = profiles[left + 1];
    return profiles[left].map((w, i) => w + (right[i] - w) * t);
  }

  // At the halfway point the shared edge must coincide with the pointer.
  const edges = [0];
  for (let i = 1; i < count; i++) {
    edges.push(
      widthsAt(i - 0.5)
        .slice(0, i)
        .reduce((sum, w) => sum + w, 0),
    );
  }
  edges.push(100);

  function positionAt(x: number) {
    const right = edges.findIndex((edge, i) => i > 0 && x <= edge);
    const start = edges[right - 1];
    return gsap.utils.clamp(
      0,
      count - 1,
      right - 1.5 + (x - start) / (edges[right] - start),
    );
  }

  return { widthsAt, positionAt };
}

export function useAccordionTabs(
  strip: Ref<HTMLElement | null>,
  count: () => number,
  selected: () => number,
) {
  const leaving = new Map<Element, () => void>();
  const current = new WeakMap<HTMLElement, number>();
  let mounted = false;

  function leaveTab(element: Element, done: () => void) {
    (element as HTMLElement).inert = true;
    leaving.set(element, done);
  }

  function finishLeaves() {
    for (const done of leaving.values()) done();
    leaving.clear();
  }

  watchPostEffect((cleanup) => {
    const container = strip.value!;
    const size = count();
    if (!size) return;
    const active = selected();
    const { widthsAt, positionAt } = createAccordionLayout(size, active);
    const reduced = window.matchMedia("(prefers-reduced-motion: reduce)");

    let nextIndex = 0;
    const items = Array.from(
      container.querySelectorAll<HTMLElement>(".tab-container"),
      (element) => ({
        element,
        start: 0,
        index: leaving.has(element) ? -1 : nextIndex++,
      }),
    );
    const marker = { position: active, progress: 1 };

    function render() {
      const widths = widthsAt(marker.position);
      for (const { element, start, index } of items) {
        const end = index < 0 ? 0 : widths[index];
        const width = start + (end - start) * marker.progress;
        if (current.get(element) === width) continue;
        current.set(element, width);
        element.style.setProperty("--tab-width", width + "cqw");
        if (start === 0 || index < 0 || element.style.opacity) {
          element.style.opacity = width < 6.5 ? String(width / 6.5) : "";
        }
      }
    }

    let resize: gsap.core.Tween | undefined;

    function transitionTo(position: number) {
      resize?.kill();
      // Continue from the visible frame even if the last transition was interrupted.
      for (const item of items) item.start = current.get(item.element) ?? 0;
      marker.position = position;
      marker.progress = reduced.matches ? 1 : 0;
      render();
      if (reduced.matches) {
        finishLeaves();
        return;
      }
      resize = gsap.to(marker, {
        progress: 1,
        duration: 0.24,
        ease: "power2.out",
        onUpdate: render,
        onComplete: finishLeaves,
      });
    }

    if (mounted) transitionTo(active);
    else render();
    mounted = true;
    cleanup(() => resize?.kill());
    if (size * fullWidth <= 100) return;

    const move = gsap.quickTo(marker, "position", {
      duration: 0.5,
      ease: "power2.out",
      onUpdate: render,
    });

    let returning = false;

    function aim(target: number) {
      if (returning) {
        returning = false;
        transitionTo(target);
        return;
      }
      if (reduced.matches) {
        move.tween.pause();
        marker.position = target;
        render();
      } else {
        move(target, marker.position);
      }
    }

    function point(event: PointerEvent) {
      if (event.pointerType === "touch") return;
      const { left, width } = container.getBoundingClientRect();
      const x = gsap.utils.clamp(
        0,
        100,
        ((event.clientX - left) / width) * 100,
      );
      aim(positionAt(x));
    }

    function reset() {
      // Retract the expansion in place instead of sweeping across other tabs.
      move.tween.pause();
      returning = true;
      transitionTo(active);
    }

    container.addEventListener("pointermove", point);
    container.addEventListener("pointerleave", reset);
    cleanup(() => {
      move.tween.kill();
      container.removeEventListener("pointermove", point);
      container.removeEventListener("pointerleave", reset);
    });
  });

  return leaveTab;
}
