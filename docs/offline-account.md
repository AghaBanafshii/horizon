# Local offline player profiles

Horizon keeps local player profiles separately from Microsoft accounts. A local profile is
not verified by Microsoft or Mojang, does not own Minecraft: Java Edition, and cannot
authenticate to online-mode servers.

## Create and manage profiles

Use the launcher CLI:

```sh
horizon-launcher account offline add MyPlayer
horizon-launcher account offline list
horizon-launcher account offline select MyPlayer
horizon-launcher account offline remove MyPlayer
horizon-launcher account offline disable
```

Names must be 3–16 ASCII letters, digits or underscores. Creating a profile selects it
immediately. Profiles and their selected state are saved in `offline-accounts.json` under
the launcher's data directory (including the portable data directory when Portable Mode is
enabled).

The Account settings page shows the active local profile and offers a switch back to the
selected Microsoft account. Local profile creation and management are currently exposed
through the CLI.

## Launch behavior

When a local profile is selected, the launcher's normal game-session path writes a one-use
legacy session handoff and does not contact Microsoft authentication services for that
launch. Selecting a Microsoft account in Account settings, signing in, or running
`account offline disable` turns off the local profile and restores the Microsoft account
path.

The local session file is stored in the game's sessions directory and contains only the
local player name, UUID, a placeholder access token, and the `legacy` user type. It is
not an authentication credential.

## Server compatibility

Use local profiles for single-player/offline play and servers explicitly configured for
offline-mode authentication (`online-mode=false`). Such servers do not verify the player's
identity: another player may use the same name. Do not use a local profile to impersonate
another person or to access online-mode servers. Official services and online-mode servers
require a Microsoft-authenticated Minecraft account.

## Current limitations

- Local profile creation, selection, listing and removal are available through the CLI;
  the graphical Account page shows the active local profile and can switch back to Microsoft.
- Split-screen secondary sessions continue to use Microsoft accounts.
- A local profile does not bypass Minecraft ownership checks for Microsoft accounts; it is
  a separate local-only launch mode.
