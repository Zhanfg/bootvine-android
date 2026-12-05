# Upstream integration — 2026-12-05

Upstream HoneyWhiteCloud/Bootvine-for-Android main commit
`4263d03ad2c3002552aafc53a04d329db14e5da2`, version v0.2.6, merged into
the existing fork history. Upstream bootvine-screen v0.2.0, WebUI, compatibility
probes, JSON report/provenance, configurable renderer, legacy and BLAST surfaces,
and multi-ABI packaging are retained.

Local development version: v0.2.7-dev (versionCode 270). No public release or
store registration is performed by this merge. The upstream auto-update URL and
publishing workflows are intentionally not active in this fork; upstream
copyright/author attribution is retained.

## Local integration

- Keep the original Android stage/dependency tree and timeline. Add a distinct
  Observed Root / UI subtree from our earlier evidence model, without implying
  a synchronous init dependency or claiming that inventory means success.
- KSU script inventory, execution/timeout markers, KPM result codes, scoped
  LSP/Vector events, and SystemUI faults remain in the supplemental evidence.
  The upstream synthetic/shared-window nodes remain explicitly estimates in
  upstream provenance (batch nodes are labeled). The supplemental evidence
  report is separate from the upstream JSON schema and included in WebUI
  diagnostic export. Not every ROM/root fork emits the same markers.
- One config.toml; defaults 52 columns, 112% line height, 30 FPS, 1x preview,
  4 seconds finished-node retention, 5 seconds final-frame hold.
  Existing config is preserved; legacy display-columns.conf is migrated only
  if the old TOML has no columns setting.
- Restore separate raster/display mode sizing during resolution transitions.
- Recording CI updated to use upstream asset preparation and new configuration.
- No device testing is implied by source integration or host tests.

Original upstream docs remain as references; their published defaults and
release instructions may differ from this fork.
