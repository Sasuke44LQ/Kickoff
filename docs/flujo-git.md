# Flujo Git

1. `main` está protegida (ADR-009): los cambios solo entran por PR con 1 aprobación del PM (@Sasuke44LQ, CODEOWNERS).
2. Cada issue tiene su rama desde `main`: `issue-N` (una rama por issue).
3. Se abre un PR hacia `main` enlazando la issue (`Closes #N` / `Refs #N`).
4. El CI (`.github/workflows/ci.yml`) debe pasar en verde: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo build --locked` y `cargo test --locked`.
5. Revisión del subagente `revisor-pr` y aprobación del PM (@Sasuke44LQ, CODEOWNERS, 1 aprobación).
6. Solo el PM hace merge y borra la rama.
