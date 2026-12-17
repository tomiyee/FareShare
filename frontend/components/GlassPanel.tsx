import { colors, radii, shadows } from '@/constants/theme';
import { BlurView } from 'expo-blur';
import { ReactNode, useState } from 'react';
import {
  Platform,
  Pressable,
  StyleProp,
  StyleSheet,
  View,
  ViewStyle,
} from 'react-native';
import { useReducedMotion } from 'react-native-reanimated';

type GlassPanelProps = {
  /** Panel content */
  children?: ReactNode;
  /**
   * Small card: lifts and scales while pressed. Large panels only brighten their edge.
   * @default false
   */
  card?: boolean;
  /** Called when the panel is pressed; makes the panel a button */
  onPress?: () => void;
  /** Accessible name, required when `onPress` is set */
  accessibilityLabel?: string;
  /** Extra styles for the panel */
  style?: StyleProp<ViewStyle>;
};

/**
 * A floating Spatial UI glass panel with a translucent fill, glass edge and depth shadow.
 *
 * @example
 * <GlassPanel>
 *   <Typography>Lisbon trip</Typography>
 * </GlassPanel>
 */
export function GlassPanel(props: GlassPanelProps) {
  const {
    children,
    card = false,
    onPress,
    accessibilityLabel,
    style,
  } = props;
  const reduceMotion = useReducedMotion();
  const [pressed, setPressed] = useState(false);

  const active = pressed && !!onPress;
  const lift =
    active && card && !reduceMotion
      ? { transform: [{ translateY: -4 }, { scale: 1.02 }] }
      : null;

  const body = (
    <>
      {Platform.OS === 'ios' && (
        <BlurView
          intensity={40}
          tint="dark"
          style={[StyleSheet.absoluteFill, styles.clip]}
        />
      )}
      {children}
    </>
  );

  const panelStyle = [
    styles.panel,
    active && card ? shadows.lifted : shadows.panel,
    active && { borderColor: colors.glassEdgeBright },
    lift,
    style,
  ];

  if (!onPress) {
    return <View style={panelStyle}>{body}</View>;
  }
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={accessibilityLabel}
      onPress={onPress}
      onPressIn={() => setPressed(true)}
      onPressOut={() => setPressed(false)}
      style={panelStyle}
    >
      {body}
    </Pressable>
  );
}

const styles = StyleSheet.create({
  panel: {
    padding: 24,
    borderWidth: 1,
    borderColor: colors.glass,
    borderRadius: radii.panel,
    backgroundColor: colors.glassFill,
  },
  clip: {
    borderRadius: radii.panel,
    overflow: 'hidden',
  },
});
