import { balancesFor, demoToken, demoUser, expenses, groups } from './fixtures';

/** Build a JSON response. */
function json(body: unknown, status = 200) {
  return new Response(JSON.stringify(body), {
    status,
    headers: { 'Content-Type': 'application/json' },
  });
}

/** A 404 in the API's error format. */
const notFound = () =>
  json({ error: { code: 'not_found', message: 'not found (demo)' } }, 404);

/**
 * A `fetch` for demo mode: it answers the read endpoints from fixtures and
 * never touches the network. Writes get the same answer as reads and save
 * nothing.
 */
export function mockFetch(
  ...args: Parameters<typeof fetch>
): Promise<Response> {
  return Promise.resolve(route(new Request(...args)));
}

/** Pick the fixture response for a request. */
function route(request: Request): Response {
  const path = new URL(request.url).pathname;
  const parts = path.split('/').filter(Boolean); // ['v1', ...]

  if (path === '/v1/me') return json(demoUser);
  if (path.startsWith('/v1/auth/')) {
    return json({ token: demoToken, user: demoUser });
  }
  if (path === '/v1/groups') {
    return json(groups.map(({ members: _, ...group }) => group));
  }
  if (parts[1] === 'groups' && parts[2]) {
    const group = groups.find((g) => g.id === parts[2]);
    if (!group) return notFound();
    if (parts.length === 3) return json(group);
    if (parts[3] === 'members') return json(group.members);
    if (parts[3] === 'balances') return json(balancesFor(group.id));
    if (parts[3] === 'expenses') {
      return json({ items: expenses[group.id] ?? [], next_cursor: null });
    }
  }
  if (parts[1] === 'expenses' && parts[2]) {
    const expense = Object.values(expenses)
      .flat()
      .find((e) => e.id === parts[2]);
    return expense ? json(expense) : notFound();
  }
  return notFound();
}
