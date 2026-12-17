import * as SecureStore from 'expo-secure-store';

/** SecureStore key of the FareShare session JWT. */
const TOKEN_KEY = 'fareshare.session';

/** In-memory copy of the token, read by the API client on every request. */
let currentToken: string | null = null;

/** Listeners called when the API rejects the session with a 401. */
const unauthorizedListeners = new Set<() => void>();

/** The current session token, or `null` when signed out. */
export function getToken() {
  return currentToken;
}

/** Set the in-memory token without touching SecureStore (demo mode). */
export function setMemoryToken(token: string | null) {
  currentToken = token;
}

/** Load the saved token from SecureStore into memory. */
export async function loadToken() {
  currentToken = await SecureStore.getItemAsync(TOKEN_KEY);
  return currentToken;
}

/** Save the token in SecureStore and in memory. */
export async function saveToken(token: string) {
  currentToken = token;
  await SecureStore.setItemAsync(TOKEN_KEY, token);
}

/** Remove the token from SecureStore and from memory. */
export async function clearToken() {
  currentToken = null;
  await SecureStore.deleteItemAsync(TOKEN_KEY);
}

/** Subscribe to 401 responses. Returns an unsubscribe function. */
export function onUnauthorized(listener: () => void) {
  unauthorizedListeners.add(listener);
  return () => {
    unauthorizedListeners.delete(listener);
  };
}

/** Tell subscribers that the API rejected the session. */
export function notifyUnauthorized() {
  unauthorizedListeners.forEach((listener) => listener());
}
