// Copyright 2026 Novamp OS Contributors
// SPDX-License-Identifier: Apache-2.0

//! Static device metadata and codename normalization for supported Novamp OS targets.
//!
//! Values recorded here come from verified upstream device definitions inspected during Phase 1
//! (not probed from live hardware).

/// Partition layout strategy used by a build configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartitionScheme {
    /// Traditional fixed-size non-A/B partitions with two-stage init mounting.
    StaticNonAb,
    /// Retrofitted dynamic partitions (`super` / `liblp`) pooling `system`, `vendor`, and `cust`.
    RetrofittedDynamic,
}

/// Partition sizes in bytes for a static non-A/B layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StaticPartitionSizes {
    /// `boot` partition size in bytes.
    pub boot_bytes: u64,
    /// `recovery` partition size in bytes.
    pub recovery_bytes: u64,
    /// `system` partition size in bytes.
    pub system_bytes: u64,
    /// `vendor` partition size in bytes.
    pub vendor_bytes: u64,
    /// `cache` partition size in bytes.
    pub cache_bytes: u64,
}

/// Immutable target profile describing a device Novamp OS intends to support.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceProfile {
    /// Hardware manufacturer name.
    pub vendor: &'static str,
    /// Marketing model name.
    pub model: &'static str,
    /// Canonical Novamp OS codename (Xiaomi OEM codename).
    pub codename: &'static str,
    /// Upstream LineageOS codename (differs when LineageOS has a namespace collision).
    pub upstream_lineage_codename: &'static str,
    /// SoC / platform family identifier.
    pub soc_family: &'static str,
    /// Primary CPU ABI.
    pub primary_abi: &'static str,
    /// Secondary CPU ABI.
    pub secondary_abi: &'static str,
    /// Recommended AOSP Android 13 source tag.
    pub aosp_tag: &'static str,
    /// Recommended Linux kernel major.minor line.
    pub kernel_line: &'static str,
    /// Initial bringup partition scheme.
    pub partition_scheme: PartitionScheme,
    /// Upstream-verified static partition sizes for initial bringup.
    pub static_partitions: StaticPartitionSizes,
}

/// Baseline profile for Xiaomi Redmi Note 6 Pro (`tulip` / LineageOS `twolip`).
///
/// Partition sizes match `LineageOS/android_device_xiaomi_twolip` and `sdm660-common`
/// (`lineage-20` branch, inspected 2026-12-16). Physical device sizes are not yet verified.
pub const REDMI_NOTE_6_PRO: DeviceProfile = DeviceProfile {
    vendor: "Xiaomi",
    model: "Redmi Note 6 Pro",
    codename: "tulip",
    upstream_lineage_codename: "twolip",
    soc_family: "Qualcomm Snapdragon 636 (sdm660)",
    primary_abi: "arm64-v8a",
    secondary_abi: "armeabi-v7a",
    aosp_tag: "android-13.0.0_r75",
    kernel_line: "4.19",
    partition_scheme: PartitionScheme::StaticNonAb,
    static_partitions: StaticPartitionSizes {
        boot_bytes: 0x0400_0000,
        recovery_bytes: 0x0400_0000,
        system_bytes: 3_221_225_472,
        vendor_bytes: 2_147_483_648,
        cache_bytes: 268_435_456,
    },
};

/// Normalizes a device codename alias to the canonical Novamp OS codename.
///
/// Both Xiaomi's `"tulip"` and LineageOS's `"twolip"` resolve to `"tulip"`.
/// Returns `None` for unsupported identifiers.
pub fn normalize_codename(input: &str) -> Option<&'static str> {
    let trimmed = input.trim();
    if trimmed.eq_ignore_ascii_case("tulip") || trimmed.eq_ignore_ascii_case("twolip") {
        Some("tulip")
    } else {
        None
    }
}

/// Looks up a built-in [`DeviceProfile`] by codename or upstream alias.
pub fn profile_for_codename(input: &str) -> Option<&'static DeviceProfile> {
    match normalize_codename(input) {
        Some("tulip") => Some(&REDMI_NOTE_6_PRO),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_tulip_and_twolip_aliases() {
        assert_eq!(normalize_codename("tulip"), Some("tulip"));
        assert_eq!(normalize_codename("twolip"), Some("tulip"));
        assert_eq!(normalize_codename("  TWOLIP\n"), Some("tulip"));
        assert_eq!(normalize_codename("whyred"), None);
        assert_eq!(normalize_codename(""), None);
    }

    #[test]
    fn profile_lookup_matches_static_sizes() {
        let profile = profile_for_codename("twolip").expect("twolip alias must resolve");
        assert_eq!(profile.codename, "tulip");
        assert_eq!(profile.upstream_lineage_codename, "twolip");
        assert_eq!(profile.partition_scheme, PartitionScheme::StaticNonAb);
        assert_eq!(profile.static_partitions.boot_bytes, 64 * 1024 * 1024);
        assert_eq!(profile.static_partitions.recovery_bytes, 64 * 1024 * 1024);
        assert_eq!(
            profile.static_partitions.system_bytes,
            3 * 1024 * 1024 * 1024
        );
        assert_eq!(
            profile.static_partitions.vendor_bytes,
            2 * 1024 * 1024 * 1024
        );
        assert_eq!(profile.static_partitions.cache_bytes, 256 * 1024 * 1024);
        assert_eq!(profile_for_codename("lavender"), None);
    }
}
