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
- Use visible text (tab titles, headings) as selectors. Add `testID` props when text is not unique.
