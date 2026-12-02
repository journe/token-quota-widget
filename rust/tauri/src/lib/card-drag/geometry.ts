export interface DragRect {
  left: number;
  top: number;
  right: number;
  bottom: number;
  centerX: number;
}

export interface DragPoint {
  x: number;
  y: number;
}

interface DragRow {
  top: number;
  bottom: number;
  rects: DragRect[];
}

const ROW_TOLERANCE = 1;

export function findCard(list: HTMLElement, id: string): HTMLElement | null {
  return list.querySelector<HTMLElement>(
    `[data-provider-id="${CSS.escape(id)}"]`,
  );
}

export function measureDragRects(
  list: HTMLElement,
  ids: string[],
): Map<string, DragRect> {
  const rects = new Map<string, DragRect>();
  for (const id of ids) {
    const element = findCard(list, id);
    if (!element) continue;
    const rect = element.getBoundingClientRect();
    rects.set(id, {
      left: rect.left,
      top: rect.top,
      right: rect.right,
      bottom: rect.bottom,
      centerX: rect.left + rect.width / 2,
    });
  }
  return rects;
}

export function rowMajorInsertIndex(
  ids: string[],
  draggingId: string,
  rects: Map<string, DragRect>,
  point: DragPoint,
): number {
  const rows: DragRow[] = [];
  for (const id of ids) {
    if (id === draggingId) continue;
    const rect = rects.get(id);
    if (!rect) continue;
    let row = rows.find(
      (candidate) => Math.abs(candidate.top - rect.top) <= ROW_TOLERANCE,
    );
    if (!row) {
      row = { top: rect.top, bottom: rect.bottom, rects: [] };
      rows.push(row);
    } else {
      row.bottom = Math.max(row.bottom, rect.bottom);
    }
    row.rects.push(rect);
  }

  let target = 0;
  for (const row of rows) {
    if (point.y < row.top) break;
    if (point.y > row.bottom) {
      target += row.rects.length;
      continue;
    }
    for (const rect of row.rects) {
      if (point.x > rect.centerX) target += 1;
    }
  }
  return target;
}

export function layoutOffset(
  element: HTMLElement,
  list: HTMLElement,
): { left: number; top: number } {
  if (element.offsetParent === list) {
    return { left: element.offsetLeft, top: element.offsetTop };
  }
  if (element.offsetParent === list.offsetParent) {
    return {
      left: element.offsetLeft - list.offsetLeft,
      top: element.offsetTop - list.offsetTop,
    };
  }
  const rect = element.getBoundingClientRect();
  const listRect = list.getBoundingClientRect();
  return { left: rect.left - listRect.left, top: rect.top - listRect.top };
}