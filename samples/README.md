# samples

Programas de ejemplo con su salida esperada en `expected-output.txt`. Los datos son ficticios.

| Carpeta | Qué es |
| --- | --- |
| `cooperativa-cobol/` | Proyecto COBOL con copybooks y programas sueltos en `standalone/` |
| `facturacion-delphi/` | Proyecto Delphi con unidades y programas sueltos en `standalone/` |
| `despacho-cobol/` | Proyecto COBOL con `CALL` dinámico: nombre resuelto por literales y despacho por tabla |
| `transferencias-cobol/` | Proyecto COBOL con `COPY REPLACING`: pseudo-texto, etiquetas `:P:` y `LEADING` |
| `calculo-cobol/` | Proyecto COBOL con un grupo `01` que se llama igual que su copybook (`COPY CALCULO` con `01 CALCULO`) |
| `contador-cobol/` | Proyecto COBOL donde un subprograma conserva su WORKING-STORAGE entre `CALL` de la misma ejecución, también cuando lo llama otro subprograma |

```bash
make -C samples/cooperativa-cobol run
make equivalence
```

El primer comando necesita GnuCOBOL; el segundo lo corre todo en el contenedor del runner. Documentación: [pruebas y equivalencia](https://docs.l2m.juferoga.pro/pruebas/).
