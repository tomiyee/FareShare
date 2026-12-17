import { components } from '@/api/types';
import { DEMO_TOKEN } from '@/config/demo';

export { DEMO_TOKEN as demoToken };

type Schemas = components['schemas'];

/** Fixed date so screenshots do not change between runs. */
const created = '2026-01-15T12:00:00Z';

/** The fake signed-in user in demo mode. */
export const demoUser: Schemas['User'] = {
  id: '00000000-0000-4000-8000-000000000001',
  name: 'Demo User',
  email: 'demo@example.com',
  avatar_url: null,
  created_at: created,
};

const alex = '00000000-0000-4000-8000-000000000002';
const sam = '00000000-0000-4000-8000-000000000003';

/** Members of the demo trip group. */
const tripMembers: Schemas['Member'][] = [
  {
    user_id: demoUser.id,
    name: demoUser.name,
    email: demoUser.email,
    role: 'admin',
    joined_at: created,
  },
  {
    user_id: alex,
    name: 'Alex Example',
    email: 'alex@example.com',
    role: 'member',
    joined_at: created,
  },
  {
    user_id: sam,
    name: 'Sam Sample',
    email: 'sam@example.com',
    role: 'member',
    joined_at: created,
  },
];

/** Groups the demo user is in, with members. */
export const groups: Schemas['GroupDetail'][] = [
  {
    id: '10000000-0000-4000-8000-000000000001',
    name: 'Lake trip',
    created_by: demoUser.id,
    created_at: created,
    members: tripMembers,
  },
  {
    id: '10000000-0000-4000-8000-000000000002',
    name: 'Flat bills',
    created_by: alex,
    created_at: created,
    members: tripMembers.slice(0, 2),
  },
];

/** Expenses per group id: one even split and one custom split. */
export const expenses: Record<string, Schemas['ExpenseWithSplits'][]> = {
  [groups[0]!.id]: [
    {
      id: '20000000-0000-4000-8000-000000000001',
      group_id: groups[0]!.id,
      description: 'Cabin rental',
      amount_cents: 30000,
      currency: 'USD',
      kind: 'expense',
      payer_id: demoUser.id,
      created_by: demoUser.id,
      occurred_at: created,
      created_at: created,
      splits: [
        { debtor_id: demoUser.id, share_cents: 10000 },
        { debtor_id: alex, share_cents: 10000 },
        { debtor_id: sam, share_cents: 10000 },
      ],
    },
    {
      id: '20000000-0000-4000-8000-000000000002',
      group_id: groups[0]!.id,
      description: 'Groceries',
      amount_cents: 8450,
      currency: 'USD',
      kind: 'expense',
      payer_id: alex,
      created_by: alex,
      occurred_at: created,
      created_at: created,
      splits: [
        { debtor_id: demoUser.id, share_cents: 2000 },
        { debtor_id: alex, share_cents: 4450 },
        { debtor_id: sam, share_cents: 2000 },
      ],
    },
  ],
  [groups[1]!.id]: [
    {
      id: '20000000-0000-4000-8000-000000000003',
      group_id: groups[1]!.id,
      description: 'Internet',
      amount_cents: 6000,
      currency: 'USD',
      kind: 'expense',
      payer_id: alex,
      created_by: alex,
      occurred_at: created,
      created_at: created,
      splits: [
        { debtor_id: demoUser.id, share_cents: 3000 },
        { debtor_id: alex, share_cents: 3000 },
      ],
    },
  ],
};

/** Net balance per user for each group, computed from the expenses above. */
export function balancesFor(groupId: string): Schemas['Balance'][] {
  const net = new Map<string, number>();
  for (const e of expenses[groupId] ?? []) {
    net.set(e.payer_id, (net.get(e.payer_id) ?? 0) + e.amount_cents);
    for (const s of e.splits) {
      net.set(s.debtor_id, (net.get(s.debtor_id) ?? 0) - s.share_cents);
    }
  }
  return [...net].map(([user_id, net_cents]) => ({
    user_id,
    net_cents,
    currency: 'USD',
  }));
}
