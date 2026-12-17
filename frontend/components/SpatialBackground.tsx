import { colors } from '@/constants/theme';
import { LinearGradient } from 'expo-linear-gradient';
import { ReactNode } from 'react';
import { StyleSheet, useWindowDimensions, View } from 'react-native';
import Svg, { Defs, RadialGradient, Rect, Stop } from 'react-native-svg';

type SpatialBackgroundProps = {
  /** Screen content drawn on top of the backdrop */
  children?: ReactNode;
};

/**
 * The two light orbs, as in the CSS backdrop:
 * `radial-gradient(circle at X Y, color / 0.25, transparent 35%)`.
 */
const ORBS = [
  { id: 'orbPurple', color: colors.orbPurple, x: 0.25, y: 0.25 },
  { id: 'orbBlue', color: colors.orbBlue, x: 0.75, y: 0.75 },
] as const;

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
  const { width, height } = useWindowDimensions();
  // CSS sizes a `circle` gradient to the farthest corner by default
  const radius = 0.75 * Math.hypot(width, height);

  return (
    <View style={styles.root}>
      <LinearGradient
        pointerEvents="none"
        colors={[colors.backdropStart, colors.backdropMid, colors.backdropEnd]}
        start={{ x: 0, y: 0 }}
        end={{ x: 1, y: 1 }}
        style={StyleSheet.absoluteFill}
      />
      <Svg
        pointerEvents="none"
        width={width}
        height={height}
        style={StyleSheet.absoluteFill}
      >
        <Defs>
          {ORBS.map((orb) => (
            <RadialGradient
              key={orb.id}
              id={orb.id}
              gradientUnits="userSpaceOnUse"
              cx={orb.x * width}
              cy={orb.y * height}
              r={radius}
            >
              <Stop offset={0} stopColor={orb.color} stopOpacity={0.25} />
              <Stop offset={0.35} stopColor={orb.color} stopOpacity={0} />
            </RadialGradient>
          ))}
        </Defs>
        {ORBS.map((orb) => (
          <Rect
            key={orb.id}
            width={width}
            height={height}
            fill={`url(#${orb.id})`}
          />
        ))}
      </Svg>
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
});
