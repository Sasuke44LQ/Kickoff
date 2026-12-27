## Qué cambia

Issue: #

## Definition of Done (ADR-003)
- [ ] Criterios de aceptación verificados
- [ ] Revisión del subagente `revisor-pr` y aprobación del PM (@Sasuke44LQ, CODEOWNERS)
- [ ] `cargo fmt`, `cargo clippy` y `cargo test` en verde (CI)
- [ ] Arranca y funciona sin red
- [ ] Prueba con red cortada y tras reiniciar el proceso
- [ ] Los datos persisten en SQLite local
- [ ] Las escrituras pasan por la cola outbox con UUID estable
- [ ] Idempotencia del outbox verificada (reenvío no duplica)
- [ ] Reanudación de la sincronización probada (cuando aplique)
- [ ] Regla de conflictos documentada y probada (cuando aplique)
- [ ] Sincronía documental (ADR-008): docs afectados actualizados y CAM registrado
