# Banana Calc 🍌

A desktop calculator that eats bananas. It has a real expression engine and scientific mode, plus a pile of banana-themed mini-games. Written in Rust with egui, for Linux.

## Install

Download the `.deb` from Releases, then:

```
sudo apt install ./banana-calc_<version>_amd64.deb
banana-calc
```

Sound uses `aplay` or `pw-play`, speech uses `espeak-ng`, and weather and stocks use `curl`. The calculator works without them.

## Weather location

It shows New York unless you create `~/.config/banana-calc/location.json`:

```
{"city": "Chicago", "lat": 41.88, "lon": -87.63}
```

## Build

```
cargo test
cargo build --release
```

`./release.sh` tests, builds the `.deb`, tags the version and publishes a GitHub release. `./release.sh --build-only` stops after the `.deb`.

## Versions

See [CHANGELOG.md](CHANGELOG.md). Version numbers are in `Cargo.toml`; every release has a matching Git tag.

## Credits

- Monkey sound (`assets/monkey.wav`): trimmed from [Dusky-leaf-monkey-call-kaeng-krachan.ogg](https://commons.wikimedia.org/wiki/File:Dusky-leaf-monkey-call-kaeng-krachan.ogg) by Rushenb, Wikimedia Commons, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). The trimmed clip is under the same license.
- Weather: [Open-Meteo](https://open-meteo.com/).
