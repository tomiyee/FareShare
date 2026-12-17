import { GlassPanel } from '@/components/GlassPanel';
import { SpatialBackground } from '@/components/SpatialBackground';
import { Typography } from '@/components/Typography';
import { screenStyles } from '@/constants/screen';
import { View } from 'react-native';

/**
 * Add expense tab: a glass panel placeholder.
 *
 * @example
 * <AddExpense />
 */
export default function AddExpense() {
  return (
    <SpatialBackground>
      <View style={screenStyles.center}>
        <GlassPanel style={screenStyles.panel}>
          <Typography variant="title">Add Expense Page</Typography>
        </GlassPanel>
      </View>
    </SpatialBackground>
  );
}
