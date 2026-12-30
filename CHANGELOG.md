# Changelog

All notable changes to this project are documented here.

## [0.2.0] - 2026-12-30

### Added

- `STK8321::with_address` for devices using a custom I2C address (`STK8321_I2C_ADDR_ALT` is `0x1F`).
- `STK8321::set_bandwidth` to select a value from the `bandwidth` constants.
- Documentation for all public items and a crate-level README include.
- Unit tests for axis decoding and the new-data flag.
- Cargo metadata for `rust-version`, `readme`, and `documentation`.

### Changed

- `init` returns `Result<(), I2C::Error>` instead of `Result<bool, I2C::Error>`.
- Renamed the `bandwith` module to `bandwidth`.
- Renamed `ready` to `is_ready`.
- Renamed `get_chip_id` to `chip_id`.
- `read_x`, `read_y`, and `read_z` share one axis decoding helper.
- Example updated for the renamed methods and reduced to the imports it uses.

### Fixed

- `has_new_x`, `has_new_y`, and `has_new_z` now check the `NEW_X`, `NEW_Y`, and `NEW_Z` bit (bit 0) instead of bit 7 of the output register.
- Removed the stale `clippy::new_ret_no_self` allow and corrected copy-pasted axis comments.
