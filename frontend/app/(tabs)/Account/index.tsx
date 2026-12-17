import { GlassPanel } from '@/components/GlassPanel';
import { SpatialBackground } from '@/components/SpatialBackground';
import { Typography } from '@/components/Typography';
import { screenStyles } from '@/constants/screen';
import { View } from 'react-native';

/**
 * Account tab: a glass panel placeholder.
 *
 * @example
 * <Account />
 */
export default function Account() {
  return (
    <SpatialBackground>
      <View style={screenStyles.center}>
        <GlassPanel style={screenStyles.panel}>
          <Typography variant="title">Account Page</Typography>
        </GlassPanel>
      </View>
    </SpatialBackground>
  );
}
