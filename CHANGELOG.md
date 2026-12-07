# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- **figif-core** (breaking): perceptual hashing uses `image_hasher`, the
  maintained successor of the unmaintained `img_hash`. `figif_core::hashers::ImageHash`
  is now `image_hasher::ImageHash`, so code that names `img_hash::ImageHash`
  should use `figif_core::hashers::ImageHash` instead. Its `to_base64` output
  has no `=` padding. Frames are hashed without a pixel copy, and an occasional
  hash bit can differ from 0.1.0 because frames are resized with `image` 0.25.

#### Migrating from 0.1

- Replace `img_hash::ImageHash` with `figif_core::hashers::ImageHash`, and
  drop `img_hash` from your dependencies if figif-core was its only user.
  Code that builds `image_hasher` hashers itself should depend on
  `image_hasher` 3.1.
- Hashes from 0.1 are not comparable with 0.2's `PHasher` or `DHasher`
  hashes. Recompute any stored hashes or thresholds tuned against them.
  `BlockHasher` hashes are unchanged.
- `ImageHash::from_base64` expects the unpadded form; strip trailing `=`
  from base64 strings saved by 0.1.

### Fixed

- **figif-core** (breaking): `PHasher` computes the DCT perceptual hash its
  documentation describes (median of the low-frequency DCT coefficients, as
  in libpHash). It previously computed a double gradient hash, and its hashes
  were 40 bits instead of the 64 that `hash_bits()` and `suggested_threshold()`
  assume for the default 8x8 size.

### Security

- `img_hash` pulled in `transpose` 0.1, which has a buffer overflow
  (RUSTSEC-2023-0080). The dependency tree now uses `transpose` 0.2.3.

## [0.1.0] - 2026-03-13

### Added

- **figif-core**: Core GIF analysis and optimization library
  - Perceptual frame hashing with dHash, pHash, and BlockHash algorithms
  - Automatic segment detection (static vs. motion) based on frame similarity
  - Fluent pipeline API for chaining analysis, selection, and encoding
  - Standard GIF encoder with delta-encoding optimization
  - Optional lossy encoding via `gifski` (behind `lossy` feature flag)
  - Parallel frame hashing via `rayon` (behind `parallel` feature flag)
  - Pluggable trait system: `FrameHasher`, `GifDecoder`, `GifEncoder`
- **figif**: Interactive Ratatui TUI for GIF exploration
  - Real-time frame preview with hardware-accelerated image rendering
  - Segment timeline navigation with keyboard controls
  - Per-segment operations: cap duration, collapse, speed adjust, set delay
  - Live playback preview with configurable speed
  - Export optimized GIFs with applied operations
- **figif-cli**: Headless CLI for batch GIF processing
  - `info` command for GIF metadata display
  - `analyze` command for segment breakdown analysis
  - `optimize` command with pause capping and speed adjustment
  - Shell completion generation (bash, zsh, fish, PowerShell)
  - Persistent configuration via `confy`
- Continuous integration via GitHub Actions (fmt, clippy, tests)
- Fuzz testing targets for decoder robustness

[0.1.0]: https://github.com/nickpaterno/figif/releases/tag/v0.1.0
