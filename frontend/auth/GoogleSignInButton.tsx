import { GlassPanel } from '@/components/GlassPanel';
import { Typography } from '@/components/Typography';
import * as Google from 'expo-auth-session/providers/google';
import * as WebBrowser from 'expo-web-browser';
import { useEffect } from 'react';

WebBrowser.maybeCompleteAuthSession();

/** Google OAuth client IDs, set in `frontend/.env.local`; see `.env.example`. */
export const googleClientIds = {
  webClientId: process.env.EXPO_PUBLIC_GOOGLE_WEB_CLIENT_ID,
  androidClientId: process.env.EXPO_PUBLIC_GOOGLE_ANDROID_CLIENT_ID,
  iosClientId: process.env.EXPO_PUBLIC_GOOGLE_IOS_CLIENT_ID,
};

type GoogleSignInButtonProps = {
  /** Called with the Google ID token after the user picks an account */
  onIdToken: (idToken: string) => void;
  /** Called when Google sign-in fails or is cancelled with an error */
  onError: (message: string) => void;
  /**
   * Disable the button, e.g. while the backend checks the token
   * @default false
   */
  disabled?: boolean;
};

/**
 * Opens the Google account picker and returns a Google ID token. Render it
 * only when the client IDs are set: the Google provider throws without them.
 *
 * @example
 * <GoogleSignInButton onIdToken={signIn} onError={setError} />
 */
export function GoogleSignInButton(props: GoogleSignInButtonProps) {
  const { onIdToken, onError, disabled = false } = props;
  const [request, response, promptAsync] =
    Google.useIdTokenAuthRequest(googleClientIds);

  useEffect(() => {
    if (response?.type === 'success') {
      const idToken = response.params.id_token;
      if (idToken) onIdToken(idToken);
      else onError('Google did not return an ID token.');
    } else if (response?.type === 'error') {
      onError(response.error?.message ?? 'Google sign-in failed.');
    }
  }, [response, onIdToken, onError]);

  return (
    <GlassPanel
      card
      accessibilityLabel="Sign in with Google"
      onPress={disabled || !request ? undefined : () => void promptAsync()}
    >
      <Typography>Sign in with Google</Typography>
    </GlassPanel>
  );
}
