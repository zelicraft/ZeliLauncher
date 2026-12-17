# Offline profiles

An offline profile is a Minecraft name with no Microsoft account behind it: the non-premium
accounts other launchers (MultiMC, Prism, PolyMC, PYLauncher and the rest) have always had. This
fork adds them back after [the owner gate](microsoft-account.md#the-owner-gate) removed the old
offline names; the gate itself stays for Horizon's own game.

## What an offline profile is

- A name, its UUID and nothing else. The UUID is the one an offline-mode server gives that name:
  Java's `UUID.nameUUIDFromBytes("OfflinePlayer:" + name)`, a version 3 (MD5) UUID, so single-player
  worlds, default skins and servers see the same player other launchers and vanilla's servers see.
- Names are Minecraft's: 3 to 16 letters, digits or `_`, and one row per name (any case).
- It keeps no secrets. It never asks the keychain, never reaches the Microsoft, Xbox or Minecraft
  services, and has no status to refresh or renew: `account refresh` and `account session` refuse
  it, and `account sign-out` just removes the row.
- `accounts.json` marks it `"offline": true`; a row without the field is a Microsoft account, as
  before.

## What it plays

**Minecraft: Java Edition instances** (`launcher/src/backend.rs::java_game`), with the name as
`--username`, the offline UUID as `--uuid`, `0` as `--accessToken` and `--userType legacy`. That is
what every other non-premium launcher passes, and what an offline-mode server accepts. Single
player works the same way: the world keys its player by that UUID.

The first Play downloads the instance's version, libraries and assets from Mojang's public servers,
as other launchers do, because there is no owner to ask
(`backend::download_version_for_offline`); a licensed account keeps `download_version_for_owner` and
is still asked. Java itself comes from the same place as always.

**Horizon's own game is not included.** `horizon-client` needs a Microsoft session to start (its
offline mode is the unsigned-developer one, single player only), so `account::launch_for_game`
refuses an offline profile with a message naming it, and the launcher keeps asking for an account
that owns Minecraft: Java Edition when the selected instance is a Horizon one.

## Adding and choosing one

```sh
horizon-launcher account add-offline Notch   # adds it and plays as it
horizon-launcher account list                # * Notch  b50ad385829d3141a2167e7d7539ba7f  offline profile
horizon-launcher account select Notch        # who plays, after adding others
horizon-launcher account sign-out Notch      # removes the profile
```

`account add-offline` and `account list --json` (`{"name", "uuid", "offline", "selected",
"authentication"}`) are also what a script or the MCP server can use. In Settings → Account →
Offline profile, type a name and press **Add offline profile**; the row then has **Play as** and
**Remove**, and the profile wears the UUID's default skin, as vanilla's servers show it.

## Where the rules live

- `launcher/src/account.rs`: `Account::offline`, `offline_uuid`, `offline_name`,
  `Accounts::add_offline`, the gate's `Launch::offline_profile`, and the `java_player` hand-off.
- `launcher/src/java_launch.rs`: `Player::offline` (`--userType legacy`).
- `launcher/src/backend.rs`: `download_version_for_offline`.
- `launcher/src/blocks_settings.rs` and `glass_account.rs`: the Settings rows and who-plays card.
- `launcher/src/heads.rs`: an offline profile's default skin, without asking the session server.
