import Home from '@/app/(tabs)/index';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { act, create, ReactTestRenderer } from 'react-test-renderer';

jest.mock('@/api/client', () => ({
  __esModule: true,
  default: { GET: jest.fn(() => new Promise(() => {})) },
}));

describe('Home', () => {
  it('renders the home page title', () => {
    const queryClient = new QueryClient();
    let tree: ReactTestRenderer | undefined;
    act(() => {
      tree = create(
        <QueryClientProvider client={queryClient}>
          <Home />
        </QueryClientProvider>,
      );
    });
    expect(JSON.stringify(tree?.toJSON())).toContain('Home Page');
  });
});
