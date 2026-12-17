import { getToken, notifyUnauthorized } from '@/auth/session';
import createClient, { Middleware } from 'openapi-fetch';
import { paths } from './types';

/**
 * Base URL of the FareShare API, without `/v1` (the generated paths include it).
 * Set `EXPO_PUBLIC_API_URL` in `frontend/.env.local`; see `.env.example`.
 * `localhost` only works on a device after `adb reverse tcp:3000 tcp:3000`.
 */
const baseUrl = process.env.EXPO_PUBLIC_API_URL || 'http://localhost:3000';

/**
 * Adds `Authorization: Bearer <jwt>` when signed in. A 401 on any other route
 * than `/v1/auth/*` means the session expired or the email left the access
 * list, so it signs the user out.
 */
const authMiddleware: Middleware = {
  onRequest({ request }) {
    const token = getToken();
    if (token) request.headers.set('Authorization', `Bearer ${token}`);
    return request;
  },
  onResponse({ request, response }) {
    const isAuthRoute = new URL(request.url).pathname.startsWith('/v1/auth/');
    // Ignore a 401 for a token that is no longer current (e.g. a stale
    // request that returns after a new sign-in).
    const token = getToken();
    const sentCurrentToken =
      token !== null && request.headers.get('Authorization') === `Bearer ${token}`;
    if (response.status === 401 && !isAuthRoute && sentCurrentToken) notifyUnauthorized();
    return response;
  },
};

/**
 * In demo mode, answer requests from fixtures. The `__DEV__` check keeps the
 * mocks out of release bundles.
 */
const demoFetch: typeof fetch | undefined =
  __DEV__ && process.env.EXPO_PUBLIC_DEMO_MODE === 'true'
    ? // eslint-disable-next-line @typescript-eslint/no-require-imports
      require('@/mocks/mockFetch').mockFetch
    : undefined;

const client = createClient<paths>({ baseUrl, fetch: demoFetch });
client.use(authMiddleware);

export default client;
