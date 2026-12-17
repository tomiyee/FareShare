import { colors } from '@/constants/theme';
import { ReactNode } from 'react';
import { StyleSheet, View } from 'react-native';

type SpatialBackgroundProps = {
  /** Screen content drawn on top of the backdrop */
  children?: ReactNode;
};

type OrbProps = {
  /** Orb colour */
  color: string;
  /** Orb centre as a fraction of the screen width and height */
  at: { x: `${number}%`; y: `${number}%` };
};

/** Overlapping bands that darken towards #0F3460 at the bottom, like a linear gradient */
const SHADE_BANDS = Array.from(
  { length: 10 },
  (_, i) => `${i * 10}%` as const,
);

/** Concentric rings with falling opacity, to imitate a soft radial gradient */
const ORB_RINGS = Array.from({ length: 12 }, (_, i) => ({
  size: 560 - i * 40,
  opacity: 0.02,
}));

/**
 * A blurred colour orb for the glass panels to refract.
 *
 * @example
 * <Orb color={colors.orbPurple} at={{ x: '25%', y: '25%' }} />
 */
function Orb(props: OrbProps) {
  const { color, at } = props;
  return (
    <View
      pointerEvents="none"
      style={[styles.orbAnchor, { left: at.x, top: at.y }]}
    >
      {ORB_RINGS.map((ring) => (
        <View
          key={ring.size}
          style={{
            position: 'absolute',
            width: ring.size,
            height: ring.size,
            left: -ring.size / 2,
            top: -ring.size / 2,
            borderRadius: ring.size / 2,
            backgroundColor: color,
            opacity: ring.opacity,
          }}
        />
      ))}
    </View>
  );
}

/**
 * The deep navy Spatial UI backdrop with purple and blue light orbs.
 * Use it as the root of every screen.
 *
 * @example
 * <SpatialBackground>
 *   <GlassPanel>...</GlassPanel>
 * </SpatialBackground>
 */
export function SpatialBackground(props: SpatialBackgroundProps) {
  const { children } = props;
  return (
    <View style={styles.root}>
      {SHADE_BANDS.map((top) => (
        <View
          key={top}
          pointerEvents="none"
          style={[styles.shade, { top }]}
        />
      ))}
      <Orb color={colors.orbPurple} at={{ x: '25%', y: '25%' }} />
      <Orb color={colors.orbBlue} at={{ x: '75%', y: '75%' }} />
      {children}
    </View>
  );
}

const styles = StyleSheet.create({
  root: {
    flex: 1,
    backgroundColor: colors.backdropStart,
    overflow: 'hidden',
  },
  shade: {
    ...StyleSheet.absoluteFillObject,
    backgroundColor: colors.backdropEnd,
    opacity: 0.1,
  },
  orbAnchor: {
    position: 'absolute',
    width: 0,
    height: 0,
  },
});
