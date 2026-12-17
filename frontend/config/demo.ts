/**
 * Demo mode: the app starts signed in as a fake user and the API client
 * answers from `mocks/fixtures.ts` instead of the network. Use it for
 * screenshots and Maestro flows.
 *
 * Both flags need `__DEV__`, so a release build can never turn them on, even
 * when the env vars are set. Metro inlines `__DEV__` and `EXPO_PUBLIC_*`, so
 * code behind these checks is dropped from production bundles.
 */
export const DEMO_MODE =
  __DEV__ && process.env.EXPO_PUBLIC_DEMO_MODE === 'true';

/** In demo mode, start on the sign-in screen instead of the tabs. */
export const DEMO_SIGNED_OUT =
  DEMO_MODE && process.env.EXPO_PUBLIC_DEMO_SIGNED_OUT === 'true';

/** Session token used in demo mode. It is never sent to a real server. */
export const DEMO_TOKEN = 'demo-token';
