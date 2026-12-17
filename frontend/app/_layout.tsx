import { Stack } from 'expo-router';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { DarkTheme, Theme, ThemeProvider } from '@react-navigation/native';
import { StatusBar } from 'expo-status-bar';
import { colors } from '@/constants/theme';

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
 * Root layout: Spatial UI dark theme, query client and the root stack.
 *
 * @example
 * <RootLayout />
 */
export default function RootLayout() {
  return (
    <ThemeProvider value={spatialTheme}>
      <QueryClientProvider client={queryClient}>
        <Stack>
          <Stack.Screen name="(tabs)" options={{ headerShown: false }} />
        </Stack>
        <StatusBar style="light" />
      </QueryClientProvider>
    </ThemeProvider>
  );
}
