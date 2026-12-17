# Local offline player profiles

Horizon can keep a local player identity separately from Microsoft accounts. A local
identity is not verified by Microsoft or Mojang and does not own Minecraft: Java Edition.

## Current implementation

The launcher stores local profiles in `offline-accounts.json` under its data directory.
The Rust API in `account::offline` supports:

- `add(name)`: create and select a local profile.
- `list()`: list local profiles.
- `select(name_or_uuid)`: select a local profile.
- `remove(name_or_uuid)`: remove a local profile.

When a local profile is selected, `account::session_for_game` writes a local
`legacy` session handoff instead of contacting Microsoft authentication services.
The handoff is stored in the game's sessions directory with user-only permissions
where the operating system supports them.

## Server compatibility

Use local profiles only for single-player/offline play and servers explicitly configured
for offline-mode authentication (`online-mode=false`). They cannot authenticate to
Minecraft's official services or join online-mode servers as an authenticated account.
Names and UUIDs are local identifiers, not proof of ownership or identity.

## Limitations

The first implementation exposes the profile operations as a Rust API. The graphical
Account settings and CLI commands are not wired up yet. Split-screen sessions continue
to use Microsoft accounts. A selected local profile takes precedence for the primary
game launch; remove or switch the selection before returning to Microsoft-account play.
