import { colors } from '@/constants/theme';
import { StyleSheet, Text, TextProps } from 'react-native';

type TypographyProps = TextProps & {
  /**
   * Text style: `title` for headings, `body` for white text, `muted` for secondary text
   * @default 'body'
   */
  variant?: 'title' | 'body' | 'muted';
};

/**
 * Text in the Spatial UI style: white or muted white on glass.
 *
 * @example
 * <Typography variant="title">Home Page</Typography>
 */
export function Typography(props: TypographyProps) {
  const { variant = 'body', style, ...rest } = props;
  return <Text {...rest} style={[styles[variant], style]} />;
}

const styles = StyleSheet.create({
  title: { color: colors.white, fontSize: 28, fontWeight: '700' },
  body: { color: colors.white, fontSize: 16 },
  muted: { color: colors.textMuted, fontSize: 16 },
});
