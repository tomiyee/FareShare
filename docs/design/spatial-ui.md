# Style guide: Spatial UI

FareShare (the mobile app in `frontend/` and the landing page in `site/`) uses a **Spatial UI** style, based on Apple visionOS: floating glass panels on a deep, coloured backdrop, with depth from layered shadows and light. Follow this guide for every new screen, component and page.

## Look and feel

Glass, depth, immersion, translucency. Content sits on floating panels. Panels sit on a dark navy backdrop with soft purple and blue light "orbs" for the glass to refract.

## Tokens

| Token | Value | Use |
|---|---|---|
| `glass` | `rgba(255,255,255,0.2)` | Panel borders, button fills |
| `glassFill` | `rgba(255,255,255,0.1)` | Panel fills |
| `white` | `#FFFFFF` | Main text, icons, active tab |
| `textMuted` | `rgba(255,255,255,0.8)` | Body text and captions on panels |
| `blue` | `#007AFF` | Accents: borders, fills, focus rings, large display type only |
| `green` | `#30D158` | Positive amounts ("gets back"), success |
| `orange` | `#FF9F0A` | Negative amounts ("owes"), warnings |
| Backdrop | `linear-gradient(135deg, #1A1A2E, #16213E, #0F3460)` plus purple `rgb(168 85 247 / 0.25)` and blue `rgb(59 130 246 / 0.25)` orbs | Screen and page background |

Font: the system font (`-apple-system`, SF Pro, Segoe UI). Weight 500 for buttons, 600 to 700 for headings.

Sources of truth: `frontend/constants/theme.ts` (app) and the `:root` block in `site/src/styles.css` (landing page). Change a value there, not inline.

In the app, `SpatialBackground` draws the backdrop with `expo-linear-gradient` and `react-native-svg` radial gradients. Do not fake gradients with stacked translucent views: they show visible bands.

## Components

| Concept | App (React Native) | Landing page (CSS class) |
|---|---|---|
| Backdrop | `<SpatialBackground>` | `body` |
| Large glass panel | `<GlassPanel>` | `.panel` |
| Small card that lifts on hover or press | `<GlassPanel card>` | `.panel.card` |
| Pill button | glass fill, `borderRadius: 9999` | `.button` |
| Tab bar | floating glass pill (`app/(tabs)/_layout.tsx`) | n/a |

- **Panel:** 1px `glass` border, 24px radius, `glassFill` background, backdrop blur 40px (web) or `BlurView` (iOS), shadow `0 24px 48px rgb(0 0 0 / 0.25)`, 24px padding.
- **Card:** a panel. On hover (web) or press (app) it lifts 4px, scales to 1.02 and the shadow deepens to `0 32px 64px rgb(0 0 0 / 0.35)`.
- **Large panels do not scale.** On focus their border brightens to `rgba(255,255,255,0.5)`.
- **Button:** pill, `glass` fill, border `rgba(255,255,255,0.3)`, white text. Hover: fill `rgba(255,255,255,0.3)`, scale 1.04.

## Motion and light

- Web panels have a pointer-tracked highlight: set `--mx`/`--my` from `pointermove` and draw a radial white gradient at that point.
- Transitions: 300ms for transform and shadow, 200ms for border and background.
- Always respect reduced motion: `prefers-reduced-motion` on the web, `useReducedMotion()` from Reanimated in the app. With reduced motion, no lift, scale or transition.

## Accessibility (WCAG AA)

- Text is white or `textMuted` on the dark backdrop or on glass. Both pass AA.
- `blue` (#007AFF) is under 4.5:1 on the backdrop. Do not use it for body text. Use it for fills, borders and large display type only.
- `green` and `orange` pass AA on the backdrop and can be used for amount text.
- Keep visible focus states: `outline: 3px solid #FFFFFF; outline-offset: 4px` on the web.
- Give every icon-only control an accessible name (`aria-label` on the web, `accessibilityLabel` in the app).

## Where not to use it

The style is heavy on blur and translucency. Keep long text on solid-enough panels, and prefer plain fills over blur on low-powered Android devices (the app uses blur only on iOS).
