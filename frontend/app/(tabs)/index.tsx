import client from '@/api/client';
import { GlassPanel } from '@/components/GlassPanel';
import { SpatialBackground } from '@/components/SpatialBackground';
import { Typography } from '@/components/Typography';
import { screenStyles } from '@/constants/screen';
import { useQuery } from '@tanstack/react-query';
import { View } from 'react-native';

/**
 * Home tab: a glass panel with the title and the status of the test user query.
 *
 * @example
 * <Home />
 */
export default function Home() {
  const { data, isPending, isError } = useQuery({
    queryKey: ['test'],
    queryFn: async () => {
      return (
        await client.GET('/users/{id}', {
          params: {
            path: { id: 1 },
          },
        })
      ).data;
    },
  });

  return (
    <SpatialBackground>
      <View style={screenStyles.center}>
        <GlassPanel style={screenStyles.panel}>
          <Typography variant="title">Home Page</Typography>
          <Typography variant="muted">
            {isPending ? 'Loading...' : isError ? 'Error' : data?.name}
          </Typography>
        </GlassPanel>
      </View>
    </SpatialBackground>
  );
}
