import { colors } from '@/constants/theme';
import {
  defaultSeatPositions,
  SeatPosition,
  TableShape,
} from '@/lib/quickSplit';
import { useRef } from 'react';
import { PanResponder, Pressable, StyleSheet, Text, View } from 'react-native';

const SIZE = 300;
const SEAT = 56;
const ROUND = 170;
const RECT_W = 190;
const RECT_H = 120;

/** Keeps a fraction inside the area so a seat never leaves it. */
const clamp = (v: number) =>
  Math.min(1 - SEAT / 2 / SIZE, Math.max(SEAT / 2 / SIZE, v));

type SeatProps = {
  /** Seat index; shown as P{index + 1}. */
  index: number;
  /** Where the seat's centre sits, as fractions of the table area. */
  position: SeatPosition;
  /** Draws the seat as selected. */
  selected: boolean;
  /** Optional line under the name, such as the amount owed. */
  detail?: string;
  /** Called when the seat is tapped; not tappable without it. */
  onPress?: (seat: number) => void;
  /** Called with the new position while the seat is dragged; not draggable without it. */
  onMove?: (seat: number, position: SeatPosition) => void;
  /** Called with true when a drag starts and false when it ends. */
  onDragChange?: (dragging: boolean) => void;
};

/**
 * One person at the table. It can be tapped, or dragged when `onMove` is given.
 *
 * @example
 * <Seat index={0} position={{ x: 0.5, y: 0.1 }} selected={false} onMove={move} />
 */
function Seat(props: SeatProps) {
  const { index, position, selected, detail, onPress, onMove } = props;
  // Keep the latest props for the responder, which is created once.
  const latest = useRef(props);
  latest.current = props;
  const start = useRef(position);
  const pan = useRef(
    PanResponder.create({
      onStartShouldSetPanResponder: () => !!latest.current.onMove,
      onMoveShouldSetPanResponder: () => !!latest.current.onMove,
      onPanResponderGrant: () => {
        start.current = latest.current.position;
        latest.current.onDragChange?.(true);
      },
      onPanResponderRelease: () => latest.current.onDragChange?.(false),
      onPanResponderTerminate: () => latest.current.onDragChange?.(false),
      onPanResponderMove: (_, g) => {
        latest.current.onMove?.(latest.current.index, {
          x: clamp(start.current.x + g.dx / SIZE),
          y: clamp(start.current.y + g.dy / SIZE),
        });
      },
      onPanResponderTerminationRequest: () => false,
    }),
  ).current;

  return (
    <View
      {...(onMove ? pan.panHandlers : {})}
      style={[
        styles.seat,
        {
          left: position.x * SIZE - SEAT / 2,
          top: position.y * SIZE - SEAT / 2,
        },
      ]}
    >
      <Pressable
        disabled={!onPress}
        onPress={() => onPress?.(index)}
        accessibilityLabel={`Person ${index + 1}`}
        accessibilityState={{ selected }}
        style={[styles.seatInner, selected && styles.seatOn]}
      >
        <Text style={styles.seatText}>P{index + 1}</Text>
        {detail ? (
          <Text
            style={[styles.detail, selected && styles.seatText]}
            numberOfLines={1}
            adjustsFontSizeToFit
          >
            {detail}
          </Text>
        ) : null}
      </Pressable>
    </View>
  );
}

type TableProps = {
  /** Number of seats at the table. */
  people: number;
  /**
   * Table outline.
   * @default 'round'
   */
  shape?: TableShape;
  /** Seat positions as fractions of the table area; omitted or null uses the default layout for the shape. */
  positions?: SeatPosition[] | null;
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
  /** Called while a seat is dragged; seats are not draggable without it. */
  onSeatMove?: (seat: number, position: SeatPosition) => void;
  /** Called with true when a seat drag starts and false when it ends, for example to pause scrolling. */
  onDragChange?: (dragging: boolean) => void;
};

/**
 * Draws a round or rectangular table with people seated around it. Seats sit
 * where `positions` says, and can be dragged when `onSeatMove` is given.
 *
 * @example
 * <Table people={4} shape="rect" center="$42.00" selected={[0, 2]} onSeatPress={toggle} />
 */
export function Table(props: TableProps) {
  const {
    people,
    shape = 'round',
    positions,
    center,
    caption,
    selected = [],
    seatDetail,
    onSeatPress,
    onSeatMove,
    onDragChange,
  } = props;
  const seats =
    positions && positions.length === people
      ? positions
      : defaultSeatPositions(people, shape);
  return (
    <View style={styles.box}>
      <View
        style={[styles.table, shape === 'round' ? styles.round : styles.rect]}
      >
        <Text style={styles.center}>{center}</Text>
        {caption ? <Text style={styles.caption}>{caption}</Text> : null}
      </View>
      {seats.map((position, i) => (
        <Seat
          key={i}
          index={i}
          position={position}
          selected={selected.includes(i)}
          detail={seatDetail?.(i)}
          onPress={onSeatPress}
          onMove={onSeatMove}
          onDragChange={onDragChange}
        />
      ))}
    </View>
  );
}

const styles = StyleSheet.create({
  box: { width: SIZE, height: SIZE, alignSelf: 'center' },
  table: {
    position: 'absolute',
    backgroundColor: colors.glassFill,
    borderWidth: 1,
    borderColor: colors.glass,
    alignItems: 'center',
    justifyContent: 'center',
  },
  round: {
    width: ROUND,
    height: ROUND,
    borderRadius: ROUND / 2,
    left: (SIZE - ROUND) / 2,
    top: (SIZE - ROUND) / 2,
  },
  rect: {
    width: RECT_W,
    height: RECT_H,
    borderRadius: 16,
    left: (SIZE - RECT_W) / 2,
    top: (SIZE - RECT_H) / 2,
  },
  center: { fontSize: 24, fontWeight: '700', color: colors.white },
  caption: { fontSize: 12, color: colors.textMuted },
  seat: { position: 'absolute', width: SEAT, height: SEAT },
  seatInner: {
    flex: 1,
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
  detail: { fontSize: 10, color: colors.textMuted },
});
