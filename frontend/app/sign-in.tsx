import { SignInError, useAuth } from '@/auth/AuthProvider';
import { GoogleSignInButton, googleClientIds } from '@/auth/GoogleSignInButton';
import { GlassPanel } from '@/components/GlassPanel';
import { SpatialBackground } from '@/components/SpatialBackground';
import { Typography } from '@/components/Typography';
import { DEMO_MODE } from '@/config/demo';
import { screenStyles } from '@/constants/screen';
import { Redirect } from 'expo-router';
import { useCallback, useState } from 'react';
import { Platform, StyleSheet, View } from 'react-native';

/** True when the Google client ID for this platform is set. */
const googleConfigured = Boolean(
  Platform.select({
    android: googleClientIds.androidClientId,
    ios: googleClientIds.iosClientId,
    default: googleClientIds.webClientId,
  }),
);

/**
 * First screen for signed-out users: a "Sign in with Google" button. In demo
 * mode the button signs in the fake user without Google.
 *
 * @example
 * <SignIn />
 */
export default function SignIn() {
  const { status, signIn } = useAuth();
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const handleIdToken = useCallback(
    (idToken: string) => {
      setError(null);
      setBusy(true);
      signIn(idToken)
        .catch((e: unknown) =>
          setError(
            e instanceof SignInError
              ? e.message
              : 'Could not reach the FareShare server. Check your connection and try again.',
          ),
        )
        .finally(() => setBusy(false));
    },
    [signIn],
  );

  if (status === 'signed-in') return <Redirect href="/" />;

  return (
    <SpatialBackground>
      <View style={screenStyles.center}>
        <GlassPanel style={[screenStyles.panel, styles.panel]}>
          <Typography variant="title">FareShare</Typography>
          <Typography variant="muted">
            Split expenses with your groups.
          </Typography>
          {DEMO_MODE ? (
            <GlassPanel
              card
              accessibilityLabel="Sign in with Google"
              onPress={() => handleIdToken('demo')}
            >
              <Typography>Sign in with Google</Typography>
            </GlassPanel>
          ) : googleConfigured ? (
            <GoogleSignInButton
              onIdToken={handleIdToken}
              onError={setError}
              disabled={busy}
            />
          ) : (
            <Typography variant="muted">
              Google sign-in is not set up. Set the
              EXPO_PUBLIC_GOOGLE_*_CLIENT_ID values in .env.local.
            </Typography>
          )}
          {busy && <Typography variant="muted">Signing in...</Typography>}
          {error && (
            <Typography variant="muted" accessibilityRole="alert">
              {error}
            </Typography>
          )}
        </GlassPanel>
      </View>
    </SpatialBackground>
  );
}

const styles = StyleSheet.create({
  panel: { gap: 16, maxWidth: 360 },
});
