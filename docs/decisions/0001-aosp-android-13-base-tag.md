# ADR-0001: Pin pure AOSP Android 13 base to `android-13.0.0_r75`

- **Status:** Accepted (Phase 1)
- **Date:** 2026-12-16

## Context

Novamp OS targets **pure AOSP Android 13** (API 33). Google published multiple Android 13 tags across QPR1–QPR3 (`TQ3A.230901.001` through device-specific Pixel Fold/4a branches `r80`–`r84`). Meanwhile, `LineageOS/android`'s `lineage-20.0` `default.xml` pins `refs/tags/android-13.0.0_r75`.

## Decision

Pin the initial Novamp OS AOSP manifest reference to **`refs/tags/android-13.0.0_r75`** (`TQ3A.230901.001`, Security Patch Level `2023-09-01`).

## Rationale

- Exact alignment with `LineageOS/android` `lineage-20.0` reduces merge/ABI drift when consuming compatible SDM660 CAF HALs and `sepolicy-legacy-um`.
- Newer-numbered tags `r80`–`r82` are Pixel Fold (`TQ3C`) branches; `r83`–`r84` are Pixel 4a branches on the earlier `2023-08-05` SPL.

## Consequences & risks

- **Security lifecycle:** Official Android 13 security backports ended in late 2025. `r75` is a reproducible bringup baseline, **not** a current security-patched release for daily-driver distribution.
- Re-evaluate security patch backports or migration to a newer Android branch after initial `tulip` bringup succeeds.
