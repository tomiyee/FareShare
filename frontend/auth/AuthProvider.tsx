import client from '@/api/client';
import { DEMO_MODE, DEMO_SIGNED_OUT, DEMO_TOKEN } from '@/config/demo';

import { useQueryClient } from '@tanstack/react-query';
import {
  createContext,
  ReactNode,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
} from 'react';
import {
  clearToken,
  loadToken,
  onUnauthorized,
  saveToken,
  setMemoryToken,
} from './session';

/** Where the session is: still loading from SecureStore, or known. */
export type AuthStatus = 'loading' | 'signed-in' | 'signed-out';

type AuthContextValue = {
  /** Session state; the root layout keeps the splash screen up while `loading` */
  status: AuthStatus;
  /** Exchange a Google ID token for a session. In demo mode it signs in the fake user. */
  signIn: (googleIdToken: string) => Promise<void>;
  /** Clear the session and return to the sign-in screen */
  signOut: () => Promise<void>;
};

const AuthContext = createContext<AuthContextValue | null>(null);

/** Message for a sign-in that the backend refused. */
export class SignInError extends Error {}

type AuthProviderProps = {
  /** The app, which reads the session through `useAuth()` */
  children: ReactNode;
};

/**
 * Loads the session token from SecureStore on start and provides `useAuth()`.
 * In demo mode it skips SecureStore and Google and uses a fake session.
 *
 * @example
 * <AuthProvider><Stack /></AuthProvider>
 */
export function AuthProvider(props: AuthProviderProps) {
  const { children } = props;
  const queryClient = useQueryClient();
  const [status, setStatus] = useState<AuthStatus>('loading');

  useEffect(() => {
    if (DEMO_MODE) {
      setMemoryToken(DEMO_SIGNED_OUT ? null : DEMO_TOKEN);
      setStatus(DEMO_SIGNED_OUT ? 'signed-out' : 'signed-in');
      return;
    }
    loadToken()
      .then((token) => setStatus(token ? 'signed-in' : 'signed-out'))
      .catch(() => setStatus('signed-out'));
  }, []);

  const signOut = useCallback(async () => {
    try {
      if (DEMO_MODE) setMemoryToken(null);
      else await clearToken();
    } finally {
      queryClient.clear();
      setStatus('signed-out');
    }
  }, [queryClient]);

  useEffect(
    () =>
      onUnauthorized(() => {
        void signOut();
      }),
    [signOut],
  );

  const signIn = useCallback(async (googleIdToken: string) => {
    if (DEMO_MODE) {
      setMemoryToken(DEMO_TOKEN);
      setStatus('signed-in');
      return;
    }
    const { data, response } = await client.POST('/v1/auth/google', {
      body: { id_token: googleIdToken },
    });
    if (!data) {
      throw new SignInError(
        response.status === 403
          ? 'This Google account is not on the FareShare access list. Ask the app owner to add your email.'
          : `Sign-in failed (HTTP ${response.status}). Try again.`,
      );
    }
    await saveToken(data.token);
    setStatus('signed-in');
  }, []);

  const value = useMemo(
    () => ({ status, signIn, signOut }),
    [status, signIn, signOut],
  );
  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>;
}

/** The session state and actions. Must be used inside `AuthProvider`. */
export function useAuth() {
  const value = useContext(AuthContext);
  if (!value) throw new Error('useAuth must be used inside AuthProvider');
  return value;
}
