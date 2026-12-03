# Bevy Colony

A colony game built with the [Bevy](https://bevyengine.org/) game engine (0.20).

## Running

```bash
cargo run
```

Move the colonist with **WASD** or the **arrow keys**.

The first build compiles Bevy and takes a few minutes; later builds are fast.
Dependencies are optimized even in debug builds (see `Cargo.toml`) so the game
runs smoothly during development.

## Linux dependencies

On Debian/Ubuntu, Bevy needs a few system libraries:

```bash
sudo apt-get install g++ pkg-config libx11-dev libasound2-dev libudev-dev libxkbcommon-x11-0 libwayland-dev libxkbcommon-dev
```

Windows and macOS need no extra setup. See Bevy's
[setup guide](https://bevyengine.org/learn/quick-start/getting-started/setup/)
for details.
