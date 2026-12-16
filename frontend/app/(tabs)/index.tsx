import client from '@/api/client';
import { Typography } from '@/components/Typography';
import { useQuery } from '@tanstack/react-query';
import { Text, View } from 'react-native';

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
    <View
      style={{
        flex: 1,
        justifyContent: 'center',
        alignItems: 'center',
      }}
    >
      <Text>Home Page</Text>
      <Typography>
        {isPending ? 'Loading...' : isError ? 'Error' : data?.name}
      </Typography>
    </View>
  );
}
