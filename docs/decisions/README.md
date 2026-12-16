# Architecture Decision Records (ADRs)

Short records of the technical decisions shaping Novamp OS. Update status explicitly when a decision changes.

| ADR | Title | Status | Date |
| --- | --- | --- | --- |
| [0001](0001-pure-aosp-android-13-base.md) | Pure AOSP Android 13 base (`android-13.0.0_r75`) | Accepted | Phase 1 |
| [0002](0002-community-trees-as-reference.md) | Use community device trees as technical references only | Accepted | Phase 1 |
| [0003](0003-kernel-source-policy.md) | Kernel source policy (pin `4.19.325`, do not vendor) | Accepted | Phase 1 |
| [0004](0004-dynamic-partitions-strategy.md) | Dynamic partitions strategy (static non-A/B default until verified) | Proposed | Phase 1 |
| [0005](0005-rust-integration-scope.md) | Rust integration scope (safe std-only core + selective AIDL services) | Accepted | Phase 1 |
| [0006](0006-proprietary-vendor-blobs-policy.md) | Proprietary vendor blobs policy (never commit blobs) | Accepted | Phase 1 |
| [0007](0007-4gb-ram-and-no-aggressive-ram-killer.md) | 4 GB RAM tuning and prohibition of aggressive RAM killers | Accepted | 2026-12-16 |
| [0008](0008-camera-target-modes-and-validation-gate.md) | Camera recording targets and hardware validation gate | Accepted | 2026-12-16 |
