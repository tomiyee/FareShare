import createClient from 'openapi-fetch';
import { paths } from './types';

/**
 * Base URL of the FareShare API, without `/v1` (the generated paths include it).
 * Set `EXPO_PUBLIC_API_URL` in `frontend/.env.local`; see `.env.example`.
 * `localhost` only works on a device after `adb reverse tcp:3000 tcp:3000`.
 */
const baseUrl = process.env.EXPO_PUBLIC_API_URL || 'http://localhost:3000';

const client = createClient<paths>({ baseUrl });

export default client;
