# AccountSwitcher Lite

**Switch between your Riot accounts in one click, and see each account's peak VALORANT rank and your daily shop.**

A fork of [ahizechi/AccountSwitcher](https://github.com/ahizechi/AccountSwitcher) v0.3.0, a Windows tray app that signs the
Riot Client in to the saved account you pick. The switching, ranks, Deceive support and design are the original author's
work. This fork adds two features and takes out the updater and installer.

<p>
  <img src="docs/lite-accounts.png" height="390" alt="The panel: five saved accounts with their RR, peak rank and rank icon, then Add account and Daily shop">
  <img src="docs/lite-shop.png" height="390" alt="The Shop page: four daily skins with pictures and prices, the reset timer and the VP balance">
</p>

*Sample accounts and offers.*

## What's different

### Added

- **Peak rank:** each account shows its highest VALORANT rank beside its RR, like `45 RR · Peak Dia 3`. It's the highest
  rank the account won a ranked game at or finished an act on. Ranks from before Ascendant existed are converted to
  today's, so an old Immortal still counts as Immortal.
- **Daily shop:** the signed-in account's four daily skins with pictures and prices, the reset timer, the VP balance, and
  the Night Market while it's on. It can only be viewed; the app can't buy anything.
- **API notes:** [docs/riot-client-api.md](docs/riot-client-api.md) summarises the unofficial Riot API the app reads from.

### Removed

- **Updater:** it never checks for, downloads or installs updates.
- **Self-install:** it runs from wherever you put the exe, and adds no Start menu shortcut.
- The original's release scripts, download badge and its documentation for them.

### Changed

- It keeps accounts and settings under its own names, so it can sit beside the original without sharing anything.
- A long username is shortened to make room for the rank, instead of the rank being cut off.

## Status

The automated tests run against a stand-in Riot Client and servers. Riot doesn't document the shop and rank requests, so
they can stop working whenever Riot changes them.

## Build it

There's no download yet. You need Windows 10 or 11, [Rust](https://rustup.rs) (stable, MSVC) and Visual Studio's C++
build tools.

```powershell
. .\scripts\env.ps1
Invoke-ReleaseBuild    # target\release\accountswitcher.exe
cargo test             # runs on hidden desktops against a stand-in Riot Client
```

## Use it

1. Open the exe, then click its icon by the clock.
2. Click **Add account** and enter a nickname, the Riot username and the password.
3. Click an account to sign in to it. If Riot asks for a captcha or a code, you complete it yourself.

Good to know:

- Switching closes a running Riot game without asking, unless **Ask to close games** is ticked in Settings.
- Ranks appear once you've signed in to an account through the app.
- The shop is only for the account signed in to the Riot Client, because Riot doesn't share anyone else's.
- **Deceive** (appear offline) is optional, and you download it yourself.

## Privacy

- **Passwords** are kept in Windows Credential Manager, in entries starting with `AccountSwitcherLite:`. They're only
  entered into the Riot Client.
- **Login tokens** are read from the Riot Client on your PC to ask Riot's own servers (`*.a.pvp.net`) for ranks and the
  shop. They stay in memory and go only to Riot.
- **Skin names and pictures** come from [valorant-api.com](https://valorant-api.com), a community site. It sees your IP
  address and the skin's id, never your account. Each skin is downloaded once and kept in
  `%LOCALAPPDATA%\AccountSwitcherLite\Skins`.
- **Deceive:** choosing a Deceive program makes one request to `api.github.com`, to check it against the official releases.

## Risk

Riot doesn't endorse this app. Automating the sign-in and reading ranks and the shop this way could be against its rules,
so use it at your own risk.

## Remove it

Untick **Startup** in Settings and click **Quit**, then delete the exe, the `AccountSwitcherLite:` entries in Credential
Manager, the registry key `HKEY_CURRENT_USER\Software\AccountSwitcherLite` and the folder
`%LOCALAPPDATA%\AccountSwitcherLite`.

## Credits and licence

[MIT](LICENSE), like the original, which is copyright ahizechi. The API notes are based on
[techchrism/valorant-api-docs](https://github.com/techchrism/valorant-api-docs) (MIT). The
[Geist](https://vercel.com/font) font is under the [SIL Open Font License](assets/Geist-OFL.txt).

The rank icons and the skin pictures in the screenshot belong to Riot Games and aren't covered by the MIT licence.

AccountSwitcher Lite isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone
officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are
trademarks or registered trademarks of Riot Games, Inc.
