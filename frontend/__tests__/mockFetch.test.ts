import { demoUser, groups } from '@/mocks/fixtures';
import { mockFetch } from '@/mocks/mockFetch';

describe('mockFetch', () => {
  it('returns the demo user for /v1/me', async () => {
    const response = await mockFetch('http://localhost:3000/v1/me');
    expect(await response.json()).toEqual(demoUser);
  });

  it('returns balances that sum to zero', async () => {
    const response = await mockFetch(
      `http://localhost:3000/v1/groups/${groups[0]!.id}/balances`,
    );
    const balances: { net_cents: number }[] = await response.json();
    expect(balances.reduce((sum, b) => sum + b.net_cents, 0)).toBe(0);
  });

  it('returns 404 for an unknown group', async () => {
    const response = await mockFetch('http://localhost:3000/v1/groups/nope');
    expect(response.status).toBe(404);
  });
});
