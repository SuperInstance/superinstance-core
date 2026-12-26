# Changelog

## 0.1.1

- `entity_count` no longer counts flushed entities.
- Despawning an entity twice before `flush` no longer makes `entity_count` panic.
- Flushed entities no longer stay in memory.
- README and crate docs no longer claim archetype storage, slot reuse or an enforced invariant.
