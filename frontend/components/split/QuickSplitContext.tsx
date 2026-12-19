import { SplitItem } from '@/lib/quickSplit';
import React, { createContext, useContext, useState } from 'react';

export type SplitStep = 'people' | 'items' | 'total' | 'result';

type QuickSplitState = {
  step: SplitStep;
  people: number;
  items: SplitItem[];
  draftCost: string;
  draftSharedBy: number[];
  totalText: string;
  venmo: string;
};

const initial: QuickSplitState = {
  step: 'people',
  people: 4,
  items: [],
  draftCost: '',
  draftSharedBy: [],
  totalText: '',
  venmo: '',
};

type QuickSplitValue = QuickSplitState & {
  /** Merges a partial update into the state. */
  update: (patch: Partial<QuickSplitState>) => void;
  /** Starts a new split, keeping the Venmo username. */
  reset: () => void;
};

const Ctx = createContext<QuickSplitValue | null>(null);

type QuickSplitProviderProps = {
  /** The screens that read and change the quick split. */
  children: React.ReactNode;
};

/**
 * Holds quick-split progress above the tab screens, so it survives tab switches.
 *
 * @example
 * <QuickSplitProvider><Tabs /></QuickSplitProvider>
 */
export function QuickSplitProvider(props: QuickSplitProviderProps) {
  const { children } = props;
  const [state, setState] = useState(initial);
  const value: QuickSplitValue = {
    ...state,
    update: (patch) => setState((s) => ({ ...s, ...patch })),
    reset: () => setState((s) => ({ ...initial, venmo: s.venmo })),
  };
  return <Ctx.Provider value={value}>{children}</Ctx.Provider>;
}

/** Reads the quick-split state. Must be used inside QuickSplitProvider. */
export function useQuickSplit(): QuickSplitValue {
  const v = useContext(Ctx);
  if (!v) throw new Error('useQuickSplit needs QuickSplitProvider');
  return v;
}
