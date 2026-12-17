---
name: mobile-testing
description: Test the FareShare Expo app. Use when you run unit tests (Jest), run end-to-end flows (Maestro), or look at and drive the app on an Android emulator or device (mobile-mcp, adb), including from WSL2.
---

# Mobile testing

All commands run from `frontend/` unless stated otherwise.

## Unit tests (Jest)

- `npm run test:ci` runs all tests once. `npm test` runs them in watch mode.
- Tests go in `frontend/__tests__/` and use the `jest-expo` preset with `react-test-renderer`.
- Mock `@/api/client` in tests. Do not call the real API.
- Wrap screens that use React Query in a `QueryClientProvider`.

## Demo mode (screenshots and Maestro)

A real Google sign-in needs a Google account on the device and puts personal data in screenshots. Use demo mode instead:

```sh
EXPO_PUBLIC_DEMO_MODE=true npx expo start --android --clear
```

- The app starts signed in as `Demo User` (`demo@example.com`) and the API client answers from `frontend/mocks/fixtures.ts`. It makes no network calls and needs no backend, so every run shows the same data.
- To screenshot the sign-in screen, also set `EXPO_PUBLIC_DEMO_SIGNED_OUT=true`. Its "Sign in with Google" button signs in the fake user.
- Demo mode works only in dev builds: both flags need `__DEV__`, so release builds ignore them.
- Use `--clear` when you change these flags: Metro inlines `EXPO_PUBLIC_*` values.
- Fixtures use fake names only. Add fixtures there when a screen calls a new endpoint.

## Real backend without Google

Set `DEV_AUTH=true` on a local backend and call `POST /v1/auth/dev` with `{ "email", "name" }` to get a session JWT for a test user. The backend returns 404 for it when `DEV_AUTH` is off, as on Render.

## Device access from WSL2 (adb bridge)

WSL2 cannot see the Windows emulator or USB devices directly. Use the adb server on Windows:

1. On Windows (PowerShell): `adb kill-server; adb -a nodaemon server start`. Allow `adb.exe` through Windows Firewall.
2. In WSL, from the repo root: `source scripts/adb-wsl.sh`. This exports `ADB_SERVER_SOCKET` and runs `adb devices`.
3. If `adb devices` times out, the Windows adb server is not running or the firewall blocks port 5037.

Every tool below needs `ADB_SERVER_SOCKET` set in the shell that starts it. For mobile-mcp, set it before you start Claude Code.

## Drive the app (mobile-mcp)

`.mcp.json` registers `mobile-mcp` (`@mobilenext/mobile-mcp`). Use it to list devices, launch the app, tap, type and take screenshots. Start the app first with `npx expo start --android`.

Fallback without the MCP: `adb exec-out screencap -p > screen.png`.

## End-to-end flows (Maestro)

- Install: `curl -Ls https://get.maestro.mobile.dev | bash`.
- Flows live in `frontend/.maestro/*.yaml`. `npm run e2e` runs all of them.
- The flows target Expo Go (`appId: host.exp.exponent`). Change `appId` when the project has a development build.
- Start Metro in demo mode (see above) before you run the flows. `screenshots.yaml` visits each tab and saves a screenshot; `sign-in.yaml` needs `EXPO_PUBLIC_DEMO_SIGNED_OUT=true`.
- Use visible text (tab titles, headings) as selectors. Add `testID` props when text is not unique.
