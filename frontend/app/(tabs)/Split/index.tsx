import { useQuickSplit } from '@/components/split/QuickSplitContext';
import { SpatialBackground } from '@/components/SpatialBackground';
import { Table } from '@/components/split/Table';
import { colors, radii } from '@/constants/theme';
import {
  computeOwed,
  formatCents,
  defaultSeatPositions,
  parseCents,
  SeatPosition,
  subtotalShares,
} from '@/lib/quickSplit';
import React, { useState } from 'react';
import {
  KeyboardAvoidingView,
  Modal,
  Platform,
  Pressable,
  ScrollView,
  StyleSheet,
  Text,
  TextInput,
  View,
} from 'react-native';
import QRCode from 'react-native-qrcode-svg';
import { SafeAreaView } from 'react-native-safe-area-context';

type ButtonProps = {
  /** Text on the button. */
  label: string;
  /** Called when the button is tapped. */
  onPress: () => void;
  /**
   * Draws the button greyed out and ignores taps.
   * @default false
   */
  disabled?: boolean;
  /**
   * Draws an outlined button instead of a filled one.
   * @default false
   */
  secondary?: boolean;
};

/**
 * A full-width button for the quick-split steps.
 *
 * @example
 * <Button label="Next" onPress={next} />
 */
function Button(props: ButtonProps) {
  const { label, onPress, disabled = false, secondary = false } = props;
  return (
    <Pressable
      onPress={onPress}
      disabled={disabled}
      style={[
        styles.button,
        secondary && styles.buttonSecondary,
        disabled && styles.buttonDisabled,
      ]}
    >
      <Text
        style={[styles.buttonText, secondary && styles.buttonTextSecondary]}
      >
        {label}
      </Text>
    </Pressable>
  );
}

/** Venmo profile link for a username, without a leading "@". */
function venmoUrl(username: string): string {
  return `https://venmo.com/u/${encodeURIComponent(username)}`;
}

/**
 * The quick split tab: seat people, add items and who shared them, enter the
 * final total, then see what each person owes and show a Venmo QR code.
 * Progress lives in QuickSplitProvider, so it survives tab switches.
 *
 * @example
 * <QuickSplit />
 */
export default function QuickSplit() {
  const s = useQuickSplit();
  const [showQr, setShowQr] = useState(false);
  const [dragging, setDragging] = useState(false);
  const subtotal = s.items.reduce((sum, i) => sum + i.cents, 0);
  const draftCents = parseCents(s.draftCost);
  const draftValid =
    draftCents !== null && draftCents > 0 && s.draftSharedBy.length > 0;
  const draftEmpty = s.draftCost === '' && s.draftSharedBy.length === 0;
  const totalCents = parseCents(s.totalText);
  const venmo = s.venmo.trim().replace(/^@/, '');

  const addDraft = () => {
    if (!draftValid) return s.items;
    const items = [
      ...s.items,
      {
        id: Date.now(),
        cents: draftCents!,
        sharedBy: [...s.draftSharedBy].sort(),
      },
    ];
    s.update({ items, draftCost: '', draftSharedBy: [] });
    return items;
  };

  const toggleSeat = (seat: number) =>
    s.update({
      draftSharedBy: s.draftSharedBy.includes(seat)
        ? s.draftSharedBy.filter((x) => x !== seat)
        : [...s.draftSharedBy, seat],
    });

  /** Seats the current layout, or the default one, as an editable list. */
  const currentSeats = () =>
    s.positions && s.positions.length === s.people
      ? s.positions
      : defaultSeatPositions(s.people, s.shape);

  const moveSeat = (seat: number, position: SeatPosition) =>
    s.update({
      positions: currentSeats().map((p, i) => (i === seat ? position : p)),
    });

  /** Changes the head count; keeps dragged seats and drops the removed person from every item. */
  const setPeople = (people: number) => {
    const positions = s.positions
      ? people > s.people
        ? [
            ...currentSeats(),
            ...defaultSeatPositions(people, s.shape).slice(s.people),
          ]
        : currentSeats().slice(0, people)
      : null;
    const keep = (seats: number[]) => seats.filter((x) => x < people);
    s.update({
      people,
      positions,
      draftSharedBy: keep(s.draftSharedBy),
      items: s.items
        .map((item) => ({ ...item, sharedBy: keep(item.sharedBy) }))
        .filter((item) => item.sharedBy.length > 0),
    });
  };

  let body: React.ReactNode;
  if (s.step === 'people') {
    body = (
      <>
        <Text style={styles.title}>How many people?</Text>
        <View style={styles.stepper}>
          <Button
            label="−"
            secondary
            disabled={s.people <= 2}
            onPress={() => setPeople(s.people - 1)}
          />
          <Text style={styles.count}>{s.people}</Text>
          <Button
            label="+"
            secondary
            disabled={s.people >= 12}
            onPress={() => setPeople(s.people + 1)}
          />
        </View>
        <View style={styles.stepper}>
          <Button
            label="Round"
            secondary={s.shape !== 'round'}
            onPress={() => s.update({ shape: 'round', positions: null })}
          />
          <Button
            label="Rectangle"
            secondary={s.shape !== 'rect'}
            onPress={() => s.update({ shape: 'rect', positions: null })}
          />
        </View>
        <Text style={styles.hint}>Drag people to where they sit.</Text>
        <Table
          people={s.people}
          shape={s.shape}
          positions={s.positions}
          center={`${s.people}`}
          caption="people"
          onSeatMove={moveSeat}
          onDragChange={setDragging}
        />
        {s.positions ? (
          <Button
            label="Reset seats"
            secondary
            onPress={() => s.update({ positions: null })}
          />
        ) : null}
        <Button
          label="Next: add items"
          onPress={() => s.update({ step: 'items' })}
        />
      </>
    );
  } else if (s.step === 'items') {
    body = (
      <>
        <Text style={styles.title}>Item {s.items.length + 1}</Text>
        <TextInput
          style={styles.input}
          placeholder="Cost, e.g. 12.50"
          placeholderTextColor={colors.textMuted}
          keyboardType="decimal-pad"
          value={s.draftCost}
          onChangeText={(draftCost) => s.update({ draftCost })}
        />
        <Text style={styles.hint}>Tap everyone who shared this item.</Text>
        <Table
          people={s.people}
          shape={s.shape}
          positions={s.positions}
          center={formatCents(subtotal)}
          caption="subtotal"
          selected={s.draftSharedBy}
          onSeatPress={toggleSeat}
        />
        <Button label="Add item" disabled={!draftValid} onPress={addDraft} />
        <Button
          label="Done adding items"
          secondary
          disabled={!(draftValid || (draftEmpty && s.items.length > 0))}
          onPress={() => {
            const items = addDraft();
            const sub = items.reduce((sum, i) => sum + i.cents, 0);
            s.update({
              step: 'total',
              totalText: s.totalText || (sub / 100).toFixed(2),
            });
          }}
        />
        {s.items.map((item, n) => (
          <View key={item.id} style={styles.itemRow}>
            <Text style={styles.itemText}>
              {n + 1}. {formatCents(item.cents)} ·{' '}
              {item.sharedBy.map((p) => `P${p + 1}`).join(', ')}
            </Text>
            <Pressable
              onPress={() =>
                s.update({ items: s.items.filter((x) => x.id !== item.id) })
              }
            >
              <Text style={styles.remove}>Remove</Text>
            </Pressable>
          </View>
        ))}
        <Button
          label="Back"
          secondary
          onPress={() => s.update({ step: 'people' })}
        />
      </>
    );
  } else if (s.step === 'total') {
    body = (
      <>
        <Text style={styles.title}>Final total</Text>
        <Text style={styles.hint}>
          Subtotal {formatCents(subtotal)}. Enter what you actually paid, with
          tax, tip and other charges.
        </Text>
        <TextInput
          style={styles.input}
          placeholder="Total, e.g. 84.20"
          placeholderTextColor={colors.textMuted}
          keyboardType="decimal-pad"
          value={s.totalText}
          onChangeText={(totalText) => s.update({ totalText })}
        />
        <Button
          label="Split it"
          disabled={totalCents === null || totalCents <= 0}
          onPress={() => s.update({ step: 'result' })}
        />
        <Button
          label="Back to items"
          secondary
          onPress={() => s.update({ step: 'items' })}
        />
      </>
    );
  } else {
    const owed = computeOwed(s.people, s.items, totalCents ?? 0);
    const shares = subtotalShares(s.people, s.items);
    body = (
      <>
        <Text style={styles.title}>Who owes what</Text>
        <Table
          people={s.people}
          shape={s.shape}
          positions={s.positions}
          center={formatCents(totalCents ?? 0)}
          caption={`total · subtotal ${formatCents(subtotal)}`}
          seatDetail={(i) => formatCents(owed[i] ?? 0)}
        />
        {owed.map((cents, i) => (
          <View key={i} style={styles.itemRow}>
            <Text style={styles.itemText}>Person {i + 1}</Text>
            <Text style={styles.itemText}>
              {formatCents(cents)}{' '}
              <Text style={styles.hint}>
                (
                {subtotal
                  ? (((shares[i] ?? 0) / subtotal) * 100).toFixed(1)
                  : '0'}
                %)
              </Text>
            </Text>
          </View>
        ))}
        <Text style={[styles.hint, { marginTop: 16 }]}>
          Your Venmo username
        </Text>
        <TextInput
          style={styles.input}
          placeholder="@username"
          placeholderTextColor={colors.textMuted}
          autoCapitalize="none"
          autoCorrect={false}
          value={s.venmo}
          onChangeText={(v) => s.update({ venmo: v })}
        />
        <Button
          label="Show Venmo QR code"
          disabled={!venmo}
          onPress={() => setShowQr(true)}
        />
        <Button
          label="Back to total"
          secondary
          onPress={() => s.update({ step: 'total' })}
        />
        <Button label="Start a new split" secondary onPress={s.reset} />
      </>
    );
  }

  return (
    <SpatialBackground>
      <SafeAreaView style={styles.safe} edges={['top']}>
        <KeyboardAvoidingView
          style={styles.safe}
          behavior={Platform.OS === 'ios' ? 'padding' : undefined}
        >
          <ScrollView
            contentContainerStyle={styles.content}
            keyboardShouldPersistTaps="handled"
            scrollEnabled={!dragging}
          >
            {body}
          </ScrollView>
        </KeyboardAvoidingView>
        <Modal
          visible={showQr}
          animationType="slide"
          onRequestClose={() => setShowQr(false)}
        >
          <Pressable style={styles.qrScreen} onPress={() => setShowQr(false)}>
            {venmo ? <QRCode value={venmoUrl(venmo)} size={260} /> : null}
            <Text style={styles.qrName}>@{venmo}</Text>
            <Text style={styles.qrHint}>
              Scan to pay on Venmo. Tap to close.
            </Text>
          </Pressable>
        </Modal>
      </SafeAreaView>
    </SpatialBackground>
  );
}

const styles = StyleSheet.create({
  safe: { flex: 1 },
  content: { padding: 20, paddingBottom: 140, gap: 12 },
  title: {
    color: colors.white,
    fontSize: 24,
    fontWeight: '700',
    textAlign: 'center',
  },
  hint: { color: colors.textMuted, textAlign: 'center' },
  stepper: {
    flexDirection: 'row',
    justifyContent: 'center',
    alignItems: 'center',
    gap: 20,
  },
  count: {
    color: colors.white,
    fontSize: 32,
    fontWeight: '700',
    minWidth: 48,
    textAlign: 'center',
  },
  input: {
    borderWidth: 1,
    borderColor: colors.glass,
    borderRadius: radii.panel,
    backgroundColor: colors.glassFill,
    color: colors.white,
    padding: 14,
    fontSize: 18,
  },
  button: {
    backgroundColor: colors.blue,
    borderRadius: radii.pill,
    paddingVertical: 14,
    paddingHorizontal: 20,
    alignItems: 'center',
  },
  buttonSecondary: {
    backgroundColor: colors.glassFill,
    borderWidth: 1,
    borderColor: colors.glass,
  },
  buttonDisabled: { opacity: 0.4 },
  buttonText: { color: colors.white, fontWeight: '600', fontSize: 16 },
  buttonTextSecondary: { color: colors.white },
  itemRow: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    paddingVertical: 6,
  },
  itemText: { color: colors.white, fontSize: 16 },
  remove: { color: colors.orange },
  qrScreen: {
    flex: 1,
    alignItems: 'center',
    justifyContent: 'center',
    gap: 16,
    backgroundColor: colors.white,
  },
  qrName: { fontSize: 28, fontWeight: '700' },
  qrHint: { color: '#4b5563', textAlign: 'center' },
});
