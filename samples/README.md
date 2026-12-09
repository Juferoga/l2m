# samples

Programas de ejemplo con su salida esperada en `expected-output.txt`. Los datos son ficticios.

| Carpeta | Qué es |
| --- | --- |
| `cooperativa-cobol/` | Proyecto COBOL con copybooks y programas sueltos en `standalone/` |
| `facturacion-delphi/` | Proyecto Delphi con unidades y programas sueltos en `standalone/` |
| `cuentas-delphi/` | Proyecto Delphi con una clase base de cuenta, dos subclases (ahorros y corriente), constructores y métodos virtuales |
| `herencia-units-delphi/` | Proyecto Delphi con una clase base en una unit y una subclase en otra que redefine un método virtual, con un record y un alias de la primera |
| `despacho-cobol/` | Proyecto COBOL con `CALL` dinámico: nombre resuelto por literales y despacho por tabla |
| `transferencias-cobol/` | Proyecto COBOL con `COPY REPLACING`: pseudo-texto, etiquetas `:P:` y `LEADING` |
| `calculo-cobol/` | Proyecto COBOL con un grupo `01` que se llama igual que su copybook (`COPY CALCULO` con `01 CALCULO`) |
| `contador-cobol/` | Proyecto COBOL donde un subprograma conserva su WORKING-STORAGE entre `CALL` de la misma ejecución, también cuando lo llama otro subprograma |

```bash
make -C samples/cooperativa-cobol run
make equivalence
```

`cooperativa-cobol`, `facturacion-delphi`, `cuentas-delphi`, `transferencias-cobol`, `despacho-cobol` y `calculo-cobol` también son ejemplos de proyecto en la app: una copia de sus fuentes (sin `Makefile` ni `expected-output.txt`) vive en `worker/src/project_samples/` y una prueba del worker falla si se desactualiza.

El primer comando necesita GnuCOBOL; el segundo lo corre todo en el contenedor del runner. Documentación: [pruebas y equivalencia](https://docs.l2m.juferoga.pro/pruebas/).
