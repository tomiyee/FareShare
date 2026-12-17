import { AuthProvider, useAuth } from '@/auth/AuthProvider';
import { SplashScreen, Stack } from 'expo-router';
import { useEffect } from 'react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { DarkTheme, Theme, ThemeProvider } from '@react-navigation/native';
import { StatusBar } from 'expo-status-bar';
import { colors } from '@/constants/theme';

// Keep the splash screen up until the saved session has loaded.
void SplashScreen.preventAutoHideAsync();

/** Global query client instance */
const queryClient = new QueryClient();

/** Spatial UI is dark-only: glass panels on a deep navy backdrop */
const spatialTheme: Theme = {
  ...DarkTheme,
  colors: {
    ...DarkTheme.colors,
    primary: colors.white,
    background: colors.backdropMid,
    card: colors.backdropMid,
    text: colors.white,
    border: colors.glass,
  },
};

/**
 * Root stack. Keeps the splash screen up while the session loads; the
 * `(tabs)` layout and the sign-in screen redirect on the session status.
 *
 * @example
 * <RootStack />
 */
function RootStack() {
  const { status } = useAuth();

  useEffect(() => {
    if (status !== 'loading') void SplashScreen.hideAsync();
  }, [status]);

  if (status === 'loading') return null;
  return (
    <Stack screenOptions={{ headerShown: false }}>
      <Stack.Screen name="(tabs)" />
      <Stack.Screen name="sign-in" />
    </Stack>
  );
}

/**
 * Root layout: Spatial UI dark theme, query client, session and the root stack.
 *
 * @example
 * <RootLayout />
 */
export default function RootLayout() {
  return (
    <ThemeProvider value={spatialTheme}>
      <QueryClientProvider client={queryClient}>
        <AuthProvider>
          <RootStack />
        </AuthProvider>
        <StatusBar style="light" />
      </QueryClientProvider>
    </ThemeProvider>
  );
}
