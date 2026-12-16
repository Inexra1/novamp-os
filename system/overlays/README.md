# `system/overlays/` — Runtime Resource Overlays (RRO) Plan (Phase 3)

To preserve pure AOSP 13 maintainability, UI and framework tuning should prefer **Runtime Resource Overlays (RROs)** over invasive forks of `frameworks/base` or `packages/apps/*`.

Planned minimal overlays (only created once validated on hardware):

- Display cutout / notch safe-area tuning matching Redmi Note 6 Pro (`2280x1080`, 19:9 notched).
- Conservative notification/doze/animation defaults that preserve battery and responsiveness on Adreno 509 / 4 GB RAM.
- Branding & accent theme for Novamp OS (zero LineageOS resources).
