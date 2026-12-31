<img src="static/assets/logo.webp" width="64" height="64" alt="">

# Cherry

A mod menu for PvZ2 Gardendless. It changes sun, waves, plants and zombies while you play, and it runs Lua scripts. Offline and single player.

## Download

| System | Files |
| --- | --- |
| Mac | [Universal](https://github.com/marcusccp/cherry-internal/releases/latest/download/Cherry-mac-universal.dmg), [Apple silicon](https://github.com/marcusccp/cherry-internal/releases/latest/download/Cherry-mac-arm64.dmg), [Intel](https://github.com/marcusccp/cherry-internal/releases/latest/download/Cherry-mac-x64.dmg) |
| Windows x64 | [just for you](https://github.com/marcusccp/cherry-internal/releases/latest/download/Cherry-windows-x64-user.exe), [all users](https://github.com/marcusccp/cherry-internal/releases/latest/download/Cherry-windows-x64-system.exe) |
| Windows ARM64 | [just for you](https://github.com/marcusccp/cherry-internal/releases/latest/download/Cherry-windows-arm64-user.exe), [all users](https://github.com/marcusccp/cherry-internal/releases/latest/download/Cherry-windows-arm64-system.exe) |
| Linux x64 | [AppImage](https://github.com/marcusccp/cherry-internal/releases/latest/download/Cherry-linux-x64.AppImage), [deb](https://github.com/marcusccp/cherry-internal/releases/latest/download/Cherry-linux-x64.deb), [rpm](https://github.com/marcusccp/cherry-internal/releases/latest/download/Cherry-linux-x64.rpm) |
| Linux ARM64 | [AppImage](https://github.com/marcusccp/cherry-internal/releases/latest/download/Cherry-linux-arm64.AppImage), [deb](https://github.com/marcusccp/cherry-internal/releases/latest/download/Cherry-linux-arm64.deb), [rpm](https://github.com/marcusccp/cherry-internal/releases/latest/download/Cherry-linux-arm64.rpm) |

Apple and Microsoft have not certified these apps, so the first launch is blocked. On a Mac, open System Settings, Privacy & Security, then click Open Anyway. On Windows, click More info, then Run anyway.

After that Cherry Loader updates itself when you open it. Every file carries a build certificate from GitHub: `gh attestation verify <file> -R marcusccp/cherry-internal`

## Use it

Open the game, click its tile in Cherry Loader, then click Inject. The game reopens with Cherry loaded. Press P to open the menu.

## What is here

- `src`, `src-tauri`: Cherry Loader, built with Tauri and SvelteKit
- `cherry.js`: the current Cherry build. The loader checks this file for updates.
- `site`: the website

## Build

```sh
npm ci
npm run tauri -- build
```

To release, change the version in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`, then push a tag such as `v1.7.1`. The workflow builds every system, signs the files and publishes them. Installed copies then update themselves. Signing needs the `TAURI_SIGNING_PRIVATE_KEY` secret.

Cherry is a fan project. Plants vs. Zombies and its art belong to Electronic Arts and PopCap, who have not endorsed it. Not affiliated with the PvZ2 Gardendless team.
