# Horizon Portable for Windows

1. Extract the ZIP to any writable folder, including a USB drive or `D:\Horizon`.
2. Run `Horizon-Portable.cmd`.
3. Keep the entire folder together when moving it. The launcher refreshes its location pointer on every start, so it follows the folder to a different drive letter.
4. Launcher settings, Minecraft data, downloaded builds and Offline Account profiles are stored in `portable-data`.

## Offline Account

Open Settings → Account to create/select a local profile, or use:

- `horizon-launcher.exe account offline add PlayerName`
- `horizon-launcher.exe account offline list`
- `horizon-launcher.exe account offline select PlayerName`
- `horizon-launcher.exe account offline disable`

Offline profiles are local names and UUIDs, not proof of Minecraft ownership. Use them only for single-player/offline play or servers configured with `online-mode=false`. They do not authenticate with Microsoft or official online services.

## Microsoft sign-in

Microsoft sign-in remains available for accounts that own Minecraft: Java Edition. This package omits Authenticode/SignPath signing; it does not remove Microsoft authentication.

## Notes

- No installer or administrator permission is required.
- Do not separate `portable.ps1`, `Horizon-Portable.cmd`, and `horizon-launcher.exe`.
- The first launch still needs internet access to download game files and dependencies. Portable describes data location, not an offline copy of every Minecraft version.