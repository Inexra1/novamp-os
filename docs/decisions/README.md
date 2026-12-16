# Architecture Decision Records (ADRs)

All significant technical decisions for Novamp OS are recorded here as numbered ADRs so contributors can trace rationale, alternatives, and trade-offs.

| ADR | Title | Status | Date |
| --- | --- | --- | --- |
| [0001](0001-aosp-android-13-base-tag.md) | Pin pure AOSP Android 13 base to `android-13.0.0_r75` | Accepted (Phase 1) | 2026-12-16 |
| [0002](0002-tulip-vs-twolip-codename-and-lineage-dependencies.md) | Keep `tulip` project naming while tracking upstream `twolip` & CAF deps | Accepted (Phase 1) | 2026-12-16 |
| [0003](0003-kernel-4.19-vs-4.4-strategy.md) | Target Linux 4.19 (`android_kernel_xiaomi_sdm660@lineage-20`) over 4.4 | Accepted (Phase 1) | 2026-12-16 |
| [0004](0004-static-vs-retrofitted-dynamic-partitions.md) | Start bringup with static non-A/B layout; defer retrofitted dynamic partitions | Proposed (Phase 2 verification) | 2026-12-16 |
| [0005](0005-rust-scope-and-msrv-1.64.md) | Use std-only Rust (edition 2021, MSRV `1.64.0`) with Cargo + Soong dual build | Accepted (Phase 1) | 2026-12-16 |
| [0006](0006-proprietary-vendor-blobs-policy.md) | Prohibit proprietary vendor blobs in Git; extract locally with provenance tracking | Accepted (Phase 1) | 2026-12-16 |
