# Portable launcher

Horizon supports an opt-in portable data layout. Create an empty file named `portable`
in the same directory as the Horizon launcher executable, then start the launcher.

When the marker is present, mutable data is stored in `portable-data/` beside the
executable:

- `portable-data/launcher/`: launcher settings, accounts, caches and downloaded builds
- `portable-data/game/`: game data and player worlds
- `portable-data/build/`: build tool data

Move or back up the entire install directory, including `portable-data/`, to keep
the launcher state together. The marker is opt-in; without it, Horizon keeps using
the configured platform data folders.

The explicit `HORIZON_LAUNCHER_HOME` and `HORIZON_HOME` environment overrides
remain available for scripts and isolated setups. Keep the portable directory
somewhere the current user can write to; do not use a protected application
installation directory.
