# `system/sepolicy/` — Enforcing SELinux Plan (Phase 3)

Novamp OS requires **SELinux Enforcing** on release/user builds. No `.te` rules are committed before testing against an actual synced AOSP 13 + `device/qcom/sepolicy-legacy-um` policy graph.

Planned Phase 3 minimal additions:

- `novamp_diag_service` domain (`init_daemon_domain`) allowed only `read` on `proc_meminfo`/`proc_loadavg` and `binder_use`/`add_service`.
- Gate `find` access via signature permission `org.novamp.permission.READ_DIAGNOSTICS` for `NovampSettings` and `NovampMonitor`.
- Never add `permissive` domains or `sys_admin`/`kill` capabilities for Novamp services.
