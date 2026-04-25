# azzuro

Rust parsing library for the [ZCS Azzurro Portal](https://azzurroportal.com) API.

Retrieve solar production, battery state, and energy consumption/import/export data from ZCS-compatible inverters and storage systems.

## Features

- **Historic data** — query time-series values (power, energy, battery SoC, …) for any 24-hour window
- **Realtime data** — get the latest snapshot values for each device
- **Device alarms** — check active alarm codes on inverters and storage units

## Quick Start (Nix users)

```bash
nix develop --command codium .
```

## Usage

```toml
[dependencies]
azzuro = "0.1"
```

## API coverage

| Endpoint        | Description                                      |
|-----------------|--------------------------------------------------|
| `historicData`  | Daily time-series data (max 24 h window)         |
| `realtimeData`  | First/last values per device                     |
| `deviceAlarm`   | Current alarm status and last-update timestamp   |

## Roadmap

* [ ] `historicData` request & response parsing
* [ ] `realtimeData` request & response parsing
* [ ] `deviceAlarm` request & response parsing
