import { useAuth } from '@/auth/AuthProvider';
import { QuickSplitProvider } from '@/components/split/QuickSplitContext';
import { IconSymbol } from '@/components/ui/IconSymbol';
import { colors, radii, shadows } from '@/constants/theme';
import { BlurView } from 'expo-blur';
import { Redirect, Tabs } from 'expo-router';
import { Platform, StyleSheet, View } from 'react-native';

/**
 * Glass fill behind the floating tab bar (blurred on iOS).
 *
 * @example
 * <Tabs screenOptions={{ tabBarBackground: TabBarBackground }} />
 */
const TabBarBackground = () =>
  Platform.OS === 'ios' ? (
    <BlurView intensity={40} tint="dark" style={styles.tabBarFill} />
  ) : (
    <View style={[styles.tabBarFill, styles.tabBarFillSolid]} />
  );

/**
 * Tab navigator with a floating glass pill tab bar. Signed-out users go to `/sign-in`.
 *
 * @example
 * <TabsLayout />
 */
const TabsLayout = () => {
  const { status } = useAuth();
  if (status === 'signed-out') return <Redirect href="/sign-in" />;

  return (
    <QuickSplitProvider>
      <Tabs
        screenOptions={{
          headerShown: false,
          tabBarActiveTintColor: colors.white,
          tabBarInactiveTintColor: colors.textMuted,
          tabBarActiveBackgroundColor: colors.glass,
          tabBarBackground: TabBarBackground,
          tabBarStyle: styles.tabBar,
          tabBarItemStyle: styles.tabBarItem,
          tabBarLabelStyle: styles.tabBarLabel,
        }}
      >
        <Tabs.Screen
          name="index"
          options={{
            title: 'Home',
            tabBarAccessibilityLabel: 'Home',
            tabBarIcon: ({ color }) => (
              <IconSymbol name="house.fill" color={color} />
            ),
          }}
        />
        <Tabs.Screen
          name="Split/index"
          options={{
            title: 'Split',
            tabBarAccessibilityLabel: 'Quick split',
            tabBarIcon: ({ color }) => (
              <IconSymbol name="person.3.fill" color={color} />
            ),
          }}
        />
        <Tabs.Screen
          name="AddExpense/index"
          options={{
            title: 'Expense',
            tabBarAccessibilityLabel: 'Add expense',
            tabBarIcon: ({ color }) => <IconSymbol name="plus" color={color} />,
          }}
        />
        <Tabs.Screen
          name="Account/index"
          options={{
            title: 'Account',
            tabBarAccessibilityLabel: 'Account',
            tabBarIcon: ({ color }) => (
              <IconSymbol name="person.crop.circle.fill" color={color} />
            ),
          }}
        />
      </Tabs>
    </QuickSplitProvider>
  );
};

const styles = StyleSheet.create({
  tabBar: {
    position: 'absolute',
    left: 16,
    right: 16,
    bottom: 24,
    marginHorizontal: 16,
    height: 68,
    paddingTop: 8,
    paddingBottom: 8,
    borderTopWidth: 1,
    borderWidth: 1,
    borderTopColor: colors.glass,
    borderColor: colors.glass,
    borderRadius: radii.pill,
    backgroundColor: 'transparent',
    ...shadows.panel,
  },
  tabBarFill: {
    ...StyleSheet.absoluteFillObject,
    borderRadius: radii.pill,
    overflow: 'hidden',
  },
  tabBarFillSolid: {
    backgroundColor: colors.glassFill,
  },
  tabBarItem: {
    marginHorizontal: 4,
    borderRadius: radii.pill,
    overflow: 'hidden',
  },
  tabBarLabel: {
    fontSize: 12,
    fontWeight: '500',
  },
});

export default TabsLayout;
