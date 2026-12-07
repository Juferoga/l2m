# worker

Worker y motor de traducción en Rust. Toma jobs de Valkey, los reclama con un lease y guarda el resultado en MySQL. El motor también funciona como CLI.

```mermaid
flowchart LR
    S[COBOL o Delphi] --> P[Lexer y parser]
    P --> L[Lowering]
    L --> IR[IR]
    IR --> T[Transformaciones y reglas]
    T --> E[Emisor Java, Node, Python, Go o Rust]
    E --> R[Código y reporte]
```

```bash
cd worker && cargo test
cargo run --release -- translate --from cobol --to java < ../samples/cooperativa-cobol/standalone/DESAFIO.cbl
```

Documentación: [motor y reglas](https://docs.l2m.juferoga.pro/motor/) y [robustez](https://docs.l2m.juferoga.pro/robustez/).
