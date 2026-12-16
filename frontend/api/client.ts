import createClient from 'openapi-fetch';
import { paths } from './types';

/**
 * Base URL of the FareShare API. Set `EXPO_PUBLIC_API_URL` in `frontend/.env.local`
 * (for example `http://<your-LAN-IP>:3000`) so a device or emulator can reach the dev backend.
 */
const baseUrl = process.env.EXPO_PUBLIC_API_URL ?? 'http://localhost:3000';

const client = createClient<paths>({ baseUrl });

export default client;
