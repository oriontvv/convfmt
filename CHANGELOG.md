# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]


## [2.4.1] - 2026-12-27
### Added
- nix support

### Fixed
- jsonl extra newlines [#248](https://github.com/oriontvv/convfmt/pull/248), thanks @maximillions-dev for the report


## [2.4.0] - 2026-10-26
- Dotenv format [#221](https://github.com/oriontvv/convfmt/pull/221)


## [2.3.4] - 2026-10-25
### Added
- publish release build to homebrew [tap](https://github.com/oriontvv/homebrew-tap)


## [2.3.3] - 2026-10-24
### Added
- ignore-unsupported option: drops values the target format has no representation for (today `null`, for `toml` and `plist`), so that such conversions go through instead of failing.

### Fixed
- csv output writes an empty cell for `null` instead of the literal `null`, which is what csv input already reads back as `null`


## [2.3.2] - 2026-10-24
### Added
- dockerhub deploy


## [2.3.1] - 2026-10-19
### Fixed
- wasm deploy


## [2.3.0] - 2026-10-18
### Added
- web version: the library is compiled to wasm and published to [github pages](https://oriontvv.github.io/convfmt/) on every release tag

### Changed
- `hocon_` is built without default features: no more `reqwest`/`tokio`/`hyper` in the dependency tree (and hocon became wasm-compatible). The only lost ability is `include url("http://...")` inside hocon input


## [2.2.1] - 2026-10-16
### Fixed
- binstall link for macos [#213](https://github.com/oriontvv/convfmt/pull/213)


## [2.2.0] - 2026-10-15
### Added
- sort-keys option [#210](https://github.com/oriontvv/convfmt/pull/210)

### Fixed
- xml empty tag [#212](https://github.com/oriontvv/convfmt/pull/212)


## [2.1.1] - 2026-05-24
### Changed
- reduce dependency bloat, hocon is optional [#193](https://github.com/oriontvv/convfmt/pull/193), thanks @jirutka
- replace hocon unmaintained dependency bump deps with [fork by pepa65](https://github.com/pepa65/hocon)


## [2.1.0] - 2026-01-01
### Added
- plist format [#171](https://github.com/oriontvv/convfmt/pull/172)


## [2.0.0] - 2025-12-18
### Added
- toon format [#169](https://github.com/oriontvv/convfmt/pull/170)
- updated dependencies

### Changed
- json5 now always pretty printed


## [1.2.1] - 2025-09-26
### Added
- jsonl format [#150](https://github.com/oriontvv/convfmt/pull/150)
- dump hocon as json [#148](https://github.com/oriontvv/convfmt/pull/148)


## [1.1.1] - 2025-08-17
### Fixed
- xml trim [#139](https://github.com/oriontvv/convfmt/pull/139)

## [1.1.0] - 2025-06-30
### Added
- `csv` format [#133](https://github.com/oriontvv/convfmt/pull/133)

## [1.0.0] - 2025-06-29
### Added
- `hjson` format [#132](https://github.com/oriontvv/convfmt/pull/132)
- upgrade to 2024 edition

## [0.1.9] - 2025-06-11
### Added
- `xml` format #106

## [0.1.8] - 2025-06-07
### Added
- `hocon` format (as input format only) #130

## [0.1.7] - 2025-01-15
### Added
- `bson` format
- binstall support for installation
### Fixed
- Update dependencies

## [0.1.6] - 2023-09-28
### Fixed
- Issue with toml
- Update dependencies

## [0.1.5] - 2022-09-18
### Added
- `json5` format
- Using keep changelog format
- Building windows-installer in release job
### Fixed
- Fix indentation for ron on windows [#24](https://github.com/oriontvv/convfmt/pull/24)
### Removed
- `cbor` format
- homebrew packaging

## [0.1.3]  - 2022-07-17
### Added
- homebrew packaging

## [0.1.2] - 2022-07-15
### Added
- support of `compact` option for toml
- `ron` format
- `cbor` format

## [0.1.1] - 2022-06-28
### Added
- more tests

## [0.1.0] - 2022-06-28
### Added
- initial version with support of `json`, `yaml` and `toml`
- json supports `compact` option
