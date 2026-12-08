# Changelog

Versions follow ADR 0064 (0.N.x: appending = x, a break = N). No tag is set by the work branch.

## 0.2.1

Same content as 0.2.0. The tag check of v0.2.0 failed on the build service only (it could not fetch our tool repository), and the package index does not take a repeated run: use 0.2.1.

Inhaltlich gleich wie 0.2.0. Der Tag-Lauf von v0.2.0 scheiterte nur am Baudienst (unser Werkzeug-Repo liess sich nicht holen), und der Paketindex nimmt keinen wiederholten Lauf: 0.2.1 nehmen.

## 0.2.0

- Break: `View::bytes` is gone. A view is read with `View::copy_to(offset, &mut [u8])`, volatile, into memory of the reader (`View::len` says how large it is). A slice over memory another process can write is undefined behaviour (security review of the split mode, 08.12.2026).
- Written with AI help (Claude Sonnet 5.5).
- Auf Deutsch: `View::bytes` ist entfallen; gelesen wird mit `View::copy_to` in eigenen Speicher, weil ein anderer Prozess den Block jederzeit beschreiben kann. Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).

## 0.1.0

- The crate moved here from fs-kernel-components, so that both halves of transport `cpu-shared` use ONE copy: ticket names, shared-memory block (`Block`, `Handle`, `View`), checked layout (`Rows`).
- New: `Rows::tight` for the creating side (checked arithmetic, same limit as the reader); on Linux the block cannot become executable (`MFD_NOEXEC_SEAL`, kernels from 6.3); on Windows the shared handle carries read rights only.
- Written with AI help (Claude Sonnet 5.5).
- Auf Deutsch: Die crate ist aus fs-kernel-components hierher gezogen, damit beide Hälften der Übergabe `cpu-shared` dieselbe Kopie nutzen. Neu: geprüfte Rechnung auch für die erzeugende Seite; unter Linux ist der Block nicht ausführbar; unter Windows trägt das weitergegebene Handle nur Leserechte. Mit KI-Hilfe geschrieben (Claude Sonnet 5.5).
