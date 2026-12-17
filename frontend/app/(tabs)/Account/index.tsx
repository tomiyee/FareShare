import client from '@/api/client';
import { useAuth } from '@/auth/AuthProvider';
import { GlassPanel } from '@/components/GlassPanel';
import { SpatialBackground } from '@/components/SpatialBackground';
import { Typography } from '@/components/Typography';
import { screenStyles } from '@/constants/screen';
import { useQuery } from '@tanstack/react-query';
import { View } from 'react-native';

/**
 * Account tab: the signed-in user and a "Sign out" button.
 *
 * @example
 * <Account />
 */
export default function Account() {
  const { signOut } = useAuth();
  const { data: me } = useQuery({
    queryKey: ['me'],
    queryFn: async () => (await client.GET('/v1/me')).data ?? null,
  });

  return (
    <SpatialBackground>
      <View style={screenStyles.center}>
        <GlassPanel style={screenStyles.panel}>
          <Typography variant="title">Account Page</Typography>
          {me && <Typography>{me.name}</Typography>}
          {me && <Typography variant="muted">{me.email}</Typography>}
          <GlassPanel
            card
            accessibilityLabel="Sign out"
            onPress={() => void signOut()}
          >
            <Typography>Sign out</Typography>
          </GlassPanel>
        </GlassPanel>
      </View>
    </SpatialBackground>
  );
}
