// Screen-space occupancy for one canvas paint. A label never obscures a
// draggable marker or a more important label. The inspector always names
// the selection, including in crowded views with no room to draw its tag.
type Box = { x: number; y: number; halfWidth: number; halfHeight: number };
type Tag = { x: number; y: number; text: string; color: string; offset: number; priority: number };

export class Labels {
  private occupied: Box[] = [];
  private pending: Tag[] = [];

  reserve(x: number, y: number, radius: number) {
    this.occupied.push({ x, y, halfWidth: radius, halfHeight: radius });
  }

  add(x: number, y: number, text: string, color: string, offset: number, priority: number) {
    this.pending.push({ x, y, text, color, offset, priority });
  }

  paint(c: CanvasRenderingContext2D) {
    const transform = c.getTransform();
    const left = -transform.e / transform.a + 3;
    const right = left + c.canvas.width / transform.a - 6;
    const top = -transform.f / transform.d + 3;
    const bottom = top + c.canvas.height / transform.d - 6;
    c.font = "600 11px system-ui";
    for (const tag of this.pending.sort((a, b) => b.priority - a.priority)) {
      const { x, y, offset, text } = tag;
      if (x < left || x > right || y < top || y > bottom) continue;
      const width = Math.min(c.measureText(text).width + 11, right - left);
      const half = width / 2;
      const middle = Math.max(left + half, Math.min(right - half, x));
      const side = Math.abs(offset) - 9 + half;
      const options = [[middle, y + offset], [middle, y - offset], [x + side, y], [x - side, y]];
      for (const [cx, cy] of options) {
        if (cx - half < left || cx + half > right || cy - 9 < top || cy + 9 > bottom) continue;
        if (this.occupied.some((box) =>
          Math.abs(box.x - cx) < half + box.halfWidth + 2 && Math.abs(box.y - cy) < 11 + box.halfHeight
        )) continue;
        c.fillStyle = "#101e20e6";
        c.beginPath();
        c.roundRect(cx - half, cy - 9, width, 18, 4);
        c.fill();
        c.fillStyle = tag.color;
        c.fillText(text, cx, cy, width - 10);
        this.occupied.push({ x: cx, y: cy, halfWidth: half, halfHeight: 9 });
        break;
      }
    }
  }
}
