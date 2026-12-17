import { StyleSheet } from 'react-native';

/** Shared layout for the placeholder tab screens */
export const screenStyles = StyleSheet.create({
  center: {
    flex: 1,
    justifyContent: 'center',
    alignItems: 'center',
    paddingHorizontal: 24,
    paddingBottom: 96,
  },
  panel: {
    alignItems: 'center',
    gap: 8,
    minWidth: 240,
  },
});
