/** One item on the bill, split evenly by the people at `sharedBy`. */
export type SplitItem = {
  id: number;
  /** Cost in cents. */
  cents: number;
  /** Seat indexes of the people sharing this item. */
  sharedBy: number[];
};

/** Parses a money string ("12.5", "$3") into cents, or null if invalid. */
export function parseCents(text: string): number | null {
  const clean = text.replace(/[$,\s]/g, '');
  if (!/^\d*(\.\d{0,2})?$/.test(clean) || clean === '' || clean === '.') {
    return null;
  }
  return Math.round(parseFloat(clean) * 100);
}

/** Formats cents as "$12.34". */
export function formatCents(cents: number): string {
  return `$${(cents / 100).toFixed(2)}`;
}

/** Splits `total` cents into integer parts proportional to `weights` that sum exactly to `total` (largest remainder). */
function apportion(total: number, weights: number[]): number[] {
  const sum = weights.reduce((a, b) => a + b, 0);
  if (sum === 0) return weights.map(() => 0);
  const exact = weights.map((w) => (total * w) / sum);
  const parts = exact.map(Math.floor);
  let left = total - parts.reduce((a, b) => a + b, 0);
  const order = exact
    .map((x, i) => ({ i, r: x - Math.floor(x) }))
    .sort((a, b) => b.r - a.r || a.i - b.i);
  for (let k = 0; left > 0; k = (k + 1) % order.length, left--) {
    parts[order[k]!.i]!++;
  }
  return parts;
}

/** Each person's exact (fractional) share of the subtotal, in cents. */
export function subtotalShares(people: number, items: SplitItem[]): number[] {
  const shares = Array<number>(people).fill(0);
  for (const item of items) {
    for (const seat of item.sharedBy) {
      shares[seat]! += item.cents / item.sharedBy.length;
    }
  }
  return shares;
}

/** What each person owes in cents: their share of the subtotal scaled to `totalCents`; always sums to `totalCents`. */
export function computeOwed(
  people: number,
  items: SplitItem[],
  totalCents: number,
): number[] {
  return apportion(totalCents, subtotalShares(people, items));
}

/** Shape of the table drawn on the quick split screen. */
export type TableShape = 'round' | 'rect';

/** A seat position as fractions (0–1) of the table area's width and height. */
export type SeatPosition = { x: number; y: number };

/** Default seats for `people`: evenly around a circle, or evenly along a rectangle's edge. */
export function defaultSeatPositions(
  people: number,
  shape: TableShape,
): SeatPosition[] {
  const r = 0.4;
  if (shape === 'round') {
    return Array.from({ length: people }, (_, i) => {
      const a = (2 * Math.PI * i) / people - Math.PI / 2;
      return { x: 0.5 + r * Math.cos(a), y: 0.5 + r * Math.sin(a) };
    });
  }
  // Walk the perimeter of a rectangle (x 0.1–0.9, y 0.2–0.8) clockwise from the top middle.
  const w = 0.8;
  const h = 0.6;
  const perimeter = 2 * (w + h);
  return Array.from({ length: people }, (_, i) => {
    let d = ((i + 0.5) / people) * perimeter;
    if (d < w) return { x: 0.1 + d, y: 0.2 };
    d -= w;
    if (d < h) return { x: 0.9, y: 0.2 + d };
    d -= h;
    if (d < w) return { x: 0.9 - d, y: 0.8 };
    d -= w;
    return { x: 0.1, y: 0.8 - d };
  });
}
