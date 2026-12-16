# Google App Integration — Novamp OS (Android 13)

## Requested user experience

The intended Novamp OS app experience includes these Google applications:

| Application | Intended role |
| --- | --- |
| Google Play Store | App distribution and updates |
| Google Drive | Cloud file storage and sync |
| YouTube | Video streaming |
| Files by Google | Default user-facing file manager, replacing the planned Novamp Files app |

The Novamp-maintained application suite is therefore five apps: Browser, Camera, Settings, Monitor and Notes. There is no Novamp Files or Novamp Music app in the current scope.

## Important platform and licensing boundary

Google Mobile Services (GMS) is not part of AOSP. Google's official documentation says GMS is available under license and that Google apps may be preinstalled by device partners subject to Google's compatibility and licensing requirements.

Novamp is currently an independent custom-ROM project for an existing Xiaomi handset, not an approved Google device partner. Consequently:

- Do not copy Google APKs, framework libraries, proprietary services or configuration into this repository.
- Do not fetch, mirror, redistribute or commit third-party GApps bundles.
- Do not add guessed Google package names to `PRODUCT_PACKAGES`.
- Do not describe Play Store, Drive, YouTube or Files by Google as preinstalled, working or certified until there is a lawful, tested distribution path.
- Do not spoof device identity, certification state or integrity signals.
- Keep the base AOSP build independent of GMS so it remains reproducible without proprietary Google packages.

Official background:
- Google Mobile Services: https://www.android.com/gms/
- Android compatibility program: https://source.android.com/docs/compatibility/overview
- Google Play Protect certification guidance: https://support.google.com/android/answer/7165974

## Certification and custom-ROM caveat

Android compatibility is evaluated against the relevant Android Compatibility Definition Document (CDD) and Compatibility Test Suite (CTS). Passing compatibility tests is a prerequisite for eligibility to seek GMS licensing; it does not itself grant a GMS license.

Google's Play Protect guidance says certified devices include proprietary Google apps under license and have passed compatibility testing. It also identifies modified Android builds and unlocked bootloaders as possible reasons for certification failure. Google has a separate device-registration process described for custom-ROM users, but registration must not be represented as a guarantee of certification or full Play Integrity functionality.

The Redmi Note 6 Pro's existing hardware and Novamp's planned Android 13 build have not been certified by this project. Play Store sign-in, app installation, Drive sync, YouTube playback, Play Integrity-dependent apps and Google backup therefore remain unverified.

## Implementation plan

1. Keep the Android 13 base product and CI free of proprietary GMS dependencies.
2. Maintain this document as the requirements record for the desired Google-app experience.
3. During device bring-up, first validate Android framework stability, networking, storage, media playback, WebView and account-related system behaviour without pretending GMS is present.
4. Investigate an authorized Google licensing route only if Novamp later becomes eligible as a device partner. For a personal test build, any separately obtained Google software must be used only under its applicable terms and must not be redistributed by this project.
5. If an authorized integration path becomes available, implement it as a separately selectable product configuration with explicit package provenance, version pinning, licensing review and CI checks that ensure proprietary artifacts never enter the public repository.
6. Treat Files by Google as the desired default file manager only after it is legitimately installed and tested. Until then, the ROM must retain a usable AOSP file-selection/storage experience so the system is not left without basic file access.

## Resource considerations

Google apps and Play services add storage use, background components and memory pressure. The 4 GB RAM target requires measurement on the actual device. Do not disable essential Google components blindly, kill their processes, or promise a specific RAM saving without profiling.

## Current status

- Requested app list recorded: yes.
- Novamp Files removed from the planned Novamp app suite: yes.
- Google APKs or proprietary packages committed: no.
- GMS license obtained: no.
- CTS/VTS results for Novamp: not available.
- Play Protect certification: not obtained or verified.
- Google app runtime testing on Novamp: not performed.
