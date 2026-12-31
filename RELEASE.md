## New in 1.7.2

Updates also install on newer versions of Fedora. If you use the `.rpm` of 1.7.1, download this one by hand.

## New in 1.7.1

Cherry Loader updates itself. When you open it, it looks for a newer version, installs it and starts again. If you have 1.7.0, download 1.7.1 once by hand.

## New in 1.7

- The Lua tab is now Scripts. Run a file in Executor and change its controls in Extensions.
- Troll → Chaos has new Plant mods and Zombie mods cards.
- New trolls: Black Hole, Russian Roulette, Mirror Lawn, Endless zombie rain and Turn into sun.
- New plant abilities: Hungry Chomper, King Torchwood, Infinite Squash, Reverse shooter and more.
- Imp throw has three modes: Normal, Never and Spam.
- Replace incoming turns every wave zombie into the type you pick.
- Rainbow colors for the accent and each ESP color.
- Panic also suspends Always On binds.

## Which file

- **Mac:** `mac-universal` works on every Mac. `mac-arm64` is for Apple silicon and `mac-x64` is for Intel.
- **Windows:** `user` installs for you only and needs no admin rights. `system` installs for everyone on the PC. Each comes for x64 and arm64.
- **Linux:** `.AppImage` for any distribution, `.deb` for Debian and Ubuntu, `.rpm` for Fedora and openSUSE. Each comes for x64 and arm64.
- **GP-Next:** `Cherry-1.7-gpnext.zip`

Apple and Microsoft have not certified these apps, so the first launch is blocked. On a Mac, open System Settings, Privacy & Security, then click Open Anyway. On Windows, click More info, then Run anyway.

Every file carries a build certificate from GitHub. To check one: `gh attestation verify <file> -R marcusccp/cherry-internal`
