# Changelog

Versions follow ADR 0064 (0.N.x: appending = x, a break = N). No tag is set by the work branch.

## 0.1.0 (unreleased)

- The crate moved here from fs-kernel-components, so that both halves of transport `cpu-shared` use ONE copy: ticket names, shared-memory block (`Block`, `Handle`, `View`), checked layout (`Rows`).
- New: `Rows::tight` for the creating side (checked arithmetic, same limit as the reader); on Linux the block cannot become executable (`MFD_NOEXEC_SEAL`, kernels from 6.3); on Windows the shared handle carries read rights only.
- Written with AI help (Claude Sonnet 5.5).
- Auf Deutsch: Die crate ist aus fs-kernel-components hierher gezogen, damit beide Hälften der Übergabe `cpu-shared` dieselbe Kopie nutzen. Neu: geprüfte Rechnung auch für die erzeugende Seite; unter Linux ist der Block nicht ausführbar; unter Windows trägt das weitergegebene Handle nur Leserechte. Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).
