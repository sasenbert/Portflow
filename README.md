# Portflow

[**Windows 11 x64 installer**](https://tenkayro.de/github/Portflow/releases/latest/download/Portflow-Setup.exe) · [Standalone EXE](https://tenkayro.de/github/Portflow/releases/latest/download/Portflow.exe) · [All releases](https://tenkayro.de/github/Portflow/releases)

Portflow shows which apps are listening on your PC, who they’re connected to, and how much data they transfer. Search for a port like `25565` to find your Minecraft server, then select it to inspect each remote connection.

Run `Portflow.exe` directly to skip installation. In-app updates run the installer. To keep using the standalone version, download and replace the EXE manually.

## Using Portflow

- **Network map** groups connections by app. Green particles move toward your PC for downloads and orange particles move outward for uploads. Their speed and frequency reflect sampled byte rates. Select **Active only** to hide idle apps, click a node for details or press **Ctrl+F** to search.
- **Ports** lists TCP listeners and bound UDP sockets. Service names are estimates based on port numbers.
- **Traffic** requires administrator privileges. Select **Restart as administrator** in the status bar to see transfer rates and recent UDP endpoints. The installer preselects the option to request administrator access at startup. Change it in **About Portflow**. Declining the Windows prompt keeps basic monitoring available.
- **Alerts** keep working when you close the window. Enable desktop notifications or quit Portflow from the tray menu.

Portflow reads network metadata locally and never inspects packet contents. Portflow checks GitHub Releases in the background at startup and every six hours while open. A one-minute cooldown covers manual checks and restarts. Available updates appear beside the search box. It retries quietly after connection failures. Portflow looks up the current GitHub username by account ID. If the lookup fails, it tries the last verified username saved on this PC. Open **About Portflow** to check manually or install an update. Portflow verifies the download, closes, and reopens after setup.

## Build from source

Install Bun, Node.js LTS, stable Rust for Windows MSVC, Visual Studio Build Tools with **Desktop development with C++**, the Windows SDK and WebView2.

```powershell
bun install --frozen-lockfile
bun run start
```

Run `bun run check` for type checks, Clippy and tests. Use `bun run build:setup` to build an installer without publishing. For a fork, set `userId` and `repository` in `src-tauri/github.json` and replace the updater public key in `src-tauri/tauri.conf.json`. Run `gh api user --jq .id` to find your numeric GitHub ID. If you rename your account, update your Git remote. The ID stays the same.

## Releases

Both release commands use the GitHub CLI to read published releases. The first release is Portflow 1 (`1.0.0`). Each subsequent release increments the highest stable major version. Drafts and prereleases are ignored.

With the signing key configured, `bun run release:local` builds and verifies the installer locally, then restores the project version. `bun run release` requires a clean, synchronized `main` branch. It commits version changes if needed, pushes the tag and uploads the installer, its updater signature and the standalone EXE to GitHub Releases.

[Project on GitHub](https://tenkayro.de/github/Portflow) · [sasenbert](https://tenkayro.de)

