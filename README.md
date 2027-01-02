# Portflow

[**Windows 11 x64 installer**](https://tenkayro.de/github/Portflow/releases/latest/download/Portflow-Setup.exe) · [Standalone EXE](https://tenkayro.de/github/Portflow/releases/latest/download/Portflow.exe) · [All releases](https://tenkayro.de/github/Portflow/releases)

Portflow shows which apps are listening on your PC, who they’re connected to, and how much data they transfer. Search for a port like `25565` to find your Minecraft server, then select it to inspect each remote connection.

Run `Portflow.exe` directly to skip installation. In-app updates run the installer. To keep using the standalone version, download and replace the EXE manually.

## Using Portflow

- **Network map** groups connections by app. Green particles move toward your PC for downloads and orange particles move outward for uploads. Their speed and frequency reflect sampled byte rates. Select **Active only** to hide idle apps, click a node for details or press **Ctrl+F** to search.
- **Ports** lists TCP listeners and bound UDP sockets. Service names are estimates based on port numbers.
- **Traffic** requires administrator privileges. Select **Restart as administrator** in the status bar to see transfer rates and recent UDP endpoints. The installer preselects the option to request administrator access at startup. Change it in **About Portflow**. Declining the Windows prompt keeps basic monitoring available.
- **Alerts** report changes to watched TCP listeners and UDP bindings, plus unusually high observed port use in the Windows default dynamic range. Manage watches from **Health → Monitoring**. The bell marks unread alerts, and the **Activity** tab in the alert panel shows routine port openings and closures. Watches keep working in the tray. Enable desktop notifications or quit Portflow from the tray menu.
- **Diagnostics** records network snapshots to a local JSON Lines file. Stop the recording to see the summary, open the folder, or copy a prompt with the measured values and log path. Logs can include local and remote addresses and process names. Review them before sharing.

## Troubleshooting with Health

1. **Start with System check.** Run it before and during the problem. Expand an adapter to see its addresses, link speed, MTU and error counters. Expand the default routes to see which interfaces and gateways Windows has configured. Link speed describes the adapter link. To verify a destination, run a connection test. [Windows adapter counters](https://learn.microsoft.com/en-us/windows/win32/api/netioapi/ns-netioapi-mib_if_row2) · [Windows routes](https://learn.microsoft.com/en-us/windows/win32/api/netioapi/ns-netioapi-mib_ipforward_row2)
2. **Test the affected service.** In **Connection test**, enter the service hostname and TCP port. You can also prefill the test from a TCP socket’s details. A failed hostname lookup followed by a successful test against the correct IP helps isolate the problem to name resolution. A successful TCP handshake confirms that Windows reached the port, and you can then investigate the app protocol, TLS, or credentials in its client. If a stale DNS entry is plausible, clear the Windows DNS cache and repeat the same test. If Windows denies the action, restart Portflow as administrator. [Windows TCP connectivity tests](https://learn.microsoft.com/en-us/powershell/module/nettcpip/test-netconnection) · [Windows DNS client cache](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/ipconfig)
3. **Inspect TCP patterns.** Expand **TCP counters and socket states**. Compare the three-second counter samples across multiple checks. Repeated `SYN_SENT` or `CLOSE_WAIT` entries can help identify which processes to inspect. `TIME_WAIT` is part of TCP teardown. For suspected port exhaustion, verify the system’s configured range. The Portflow alert estimates observed usage of the default range from captured endpoints. [Windows TCP states](https://learn.microsoft.com/en-us/windows/win32/api/tcpmib/ns-tcpmib-mib_tcprow_owner_pid) · [Microsoft port exhaustion guide](https://learn.microsoft.com/en-us/troubleshoot/windows-client/networking/tcp-ip-port-exhaustion-troubleshooting)
4. **Save evidence or adjust monitoring.** Copy the health report for a snapshot of the checks, or open **Diagnostics** when the issue is intermittent. Use **Monitoring** to choose a one- or three-second sample interval and watch specific ports. Open Windows adapter, VPN or proxy settings directly from the tools panel when those settings are relevant. [Windows connectivity troubleshooting](https://support.microsoft.com/en-us/windows/experience/connectivity-networking/fix-wi-fi-connection-issues-in-windows)

Portflow reads network metadata locally and never inspects packet contents. Portflow checks GitHub Releases in the background at startup and every six hours while open. A one-minute cooldown covers manual checks and restarts. Available updates appear beside the search box. It retries quietly after connection failures. Portflow looks up the current GitHub username by account ID. If the lookup fails, it tries the last verified username saved on this PC. Open **About Portflow** to check manually or install an update. Portflow verifies the download, closes, and reopens after setup.

## Build from source

Install Bun, Node.js LTS, stable Rust for Windows MSVC, Visual Studio Build Tools with **Desktop development with C++**, the Windows SDK and WebView2.

```powershell
bun install --frozen-lockfile
bun run start
```

Use `bun run start:admin` for live ETW traffic in development. Confirm the Windows UAC prompt to open an elevated dev console. Exit that console with `Ctrl+C`. If another Portflow instance is running, quit it from the tray first.

While `bun run start` is running, Vite updates the UI and Tauri reloads Rust changes through Cargo. Cargo can reuse an existing debug build on the next launch. Keep `src-tauri/target` between builds to retain that cache. `bun run build` keeps the existing `dist` directory when Vite generates identical files.

Run `bun run check` for type checks, Clippy and tests. Use `bun run build:setup` to build an installer without publishing. For a fork, set `userId` and `repository` in `src-tauri/github.json` and replace the updater public key in `src-tauri/tauri.conf.json`. Run `gh api user --jq .id` to find your numeric GitHub ID. If you rename your account, update your Git remote. The ID stays the same.

## Releases

Both release commands use the GitHub CLI to read published releases. The first release is Portflow 1 (`1.0.0`). Each subsequent release increments the highest stable major version. Drafts and prereleases are ignored.

With the signing key configured, `bun run release:local` builds and verifies the installer locally, then restores the project version. `bun run release` requires a clean, synchronized `main` branch. It commits version changes if needed, pushes the tag and uploads the installer, its updater signature and the standalone EXE to GitHub Releases.

Release validation uses Cargo's debug test profile, and the installer verification can reuse that test executable. The shipped executable uses Cargo's incremental release build. Tauri embeds the frontend in the executable, so changed UI assets or a new version require an updated executable and installer. Leave the Cargo cache in place to reuse eligible Rust build artifacts.

[Project on GitHub](https://tenkayro.de/github/Portflow) · [sasenbert](https://tenkayro.de)

