/**
 * Spatial UI design tokens. See docs/design/spatial-ui.md.
 * Change values here, not inline in components.
 */
export const colors = {
  /** Panel borders and button fills */
  glass: 'rgba(255,255,255,0.2)',
  /** Panel fills */
  glassFill: 'rgba(255,255,255,0.1)',
  /** Panel border when focused or pressed */
  glassEdgeBright: 'rgba(255,255,255,0.5)',
  white: '#FFFFFF',
  /** Body text on glass (AA on the backdrop) */
  textMuted: 'rgba(255,255,255,0.8)',
  /** Accent for fills and borders only, not body text */
  blue: '#007AFF',
  green: '#30D158',
  orange: '#FF9F0A',
  backdropStart: '#1A1A2E',
  backdropMid: '#16213E',
  backdropEnd: '#0F3460',
  orbPurple: 'rgb(168,85,247)',
  orbBlue: 'rgb(59,130,246)',
} as const;

export const radii = {
  panel: 24,
  pill: 9999,
} as const;

/**
 * Layered depth shadows: rest and lifted. iOS only: Android `elevation`
 * draws a solid shape through translucent glass, so it is left out.
 */
export const shadows = {
  panel: {
    shadowColor: '#000',
    shadowOffset: { width: 0, height: 24 },
    shadowOpacity: 0.25,
    shadowRadius: 24,
  },
  lifted: {
    shadowColor: '#000',
    shadowOffset: { width: 0, height: 32 },
    shadowOpacity: 0.35,
    shadowRadius: 32,
  },
} as const;
