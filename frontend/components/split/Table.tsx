import { colors } from '@/constants/theme';
import { Pressable, StyleSheet, Text, View } from 'react-native';

type TableProps = {
  /** Number of seats around the table. */
  people: number;
  /** Text shown in the middle of the table (for example the running subtotal). */
  center: string;
  /** Small caption under the center text. */
  caption?: string;
  /**
   * Seat indexes drawn as selected.
   * @default []
   */
  selected?: number[];
  /** Optional line under each seat's name, such as the amount owed. */
  seatDetail?: (seat: number) => string | undefined;
  /** Called when a seat is tapped; seats are not tappable without it. */
  onSeatPress?: (seat: number) => void;
};

const SIZE = 300;
const SEAT = 56;
const TABLE = 170;

/**
 * Draws a round table with people seated evenly around it.
 *
 * @example
 * <Table people={4} center="$42.00" selected={[0, 2]} onSeatPress={toggle} />
 */
export function Table(props: TableProps) {
  const {
    people,
    center,
    caption,
    selected = [],
    seatDetail,
    onSeatPress,
  } = props;
  const radius = (SIZE - SEAT) / 2;
  return (
    <View style={styles.box}>
      <View style={styles.table}>
        <Text style={styles.center}>{center}</Text>
        {caption ? <Text style={styles.caption}>{caption}</Text> : null}
      </View>
      {Array.from({ length: people }, (_, i) => {
        const angle = (2 * Math.PI * i) / people - Math.PI / 2;
        const on = selected.includes(i);
        const detail = seatDetail?.(i);
        return (
          <Pressable
            key={i}
            disabled={!onSeatPress}
            onPress={() => onSeatPress?.(i)}
            accessibilityLabel={`Person ${i + 1}`}
            accessibilityState={{ selected: on }}
            style={[
              styles.seat,
              on && styles.seatOn,
              {
                left: SIZE / 2 + radius * Math.cos(angle) - SEAT / 2,
                top: SIZE / 2 + radius * Math.sin(angle) - SEAT / 2,
              },
            ]}
          >
            <Text style={[styles.seatText, on && styles.seatTextOn]}>
              P{i + 1}
            </Text>
            {detail ? (
              <Text
                style={[styles.detail, on && styles.seatTextOn]}
                numberOfLines={1}
                adjustsFontSizeToFit
              >
                {detail}
              </Text>
            ) : null}
          </Pressable>
        );
      })}
    </View>
  );
}

const styles = StyleSheet.create({
  box: { width: SIZE, height: SIZE, alignSelf: 'center' },
  table: {
    position: 'absolute',
    width: TABLE,
    height: TABLE,
    borderRadius: TABLE / 2,
    left: (SIZE - TABLE) / 2,
    top: (SIZE - TABLE) / 2,
    backgroundColor: colors.glassFill,
    borderWidth: 1,
    borderColor: colors.glass,
    alignItems: 'center',
    justifyContent: 'center',
  },
  center: { fontSize: 24, fontWeight: '700', color: colors.white },
  caption: { fontSize: 12, color: colors.textMuted },
  seat: {
    position: 'absolute',
    width: SEAT,
    height: SEAT,
    borderRadius: SEAT / 2,
    backgroundColor: colors.glassFill,
    borderWidth: 1,
    borderColor: colors.glass,
    alignItems: 'center',
    justifyContent: 'center',
    paddingHorizontal: 2,
  },
  seatOn: { backgroundColor: colors.blue, borderColor: colors.glassEdgeBright },
  seatText: { fontWeight: '700', color: colors.white },
  seatTextOn: { color: colors.white },
  detail: { fontSize: 10, color: colors.textMuted },
});
