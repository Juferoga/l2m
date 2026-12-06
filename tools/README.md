# tools

Herramientas de verificación y medición.

| Carpeta | Qué es |
| --- | --- |
| `legacy-runner/`, `equivalence/` | Imagen con GnuCOBOL y Free Pascal y prueba de equivalencia |
| `corpus/` | Descarga y traducción de código público |
| `load/`, `bench/` | Carga con k6 y paralelismo del motor |
| `chaos/` | Caídas del API, el worker y Valkey bajo carga |
| `pq/` | Revisión del intercambio TLS post-cuántico |

```mermaid
flowchart LR
    S[samples] --> O[Compilar y ejecutar original]
    S --> M[Motor]
    M --> T[Compilar y ejecutar traducción]
    O --> C{Comparar salida}
    T --> C
    C --> R[out/equivalence-report.md]
```

```bash
make equivalence
```

Documentación: [pruebas](https://docs.l2m.juferoga.pro/pruebas/), [corpus](https://docs.l2m.juferoga.pro/corpus/) y [carga](https://docs.l2m.juferoga.pro/carga/).
