import logging
from decimal import Decimal

logger = logging.getLogger(__name__)

cuenta = None
ahorro = None
primero = None
actual = None
nuevo = None
suma = 0
i = 0


class Cuenta:
    def __init__(self):
        self.titular = ""
        self.saldo = Decimal(0)
        self.movimientos = 0
        self.tasa = 0.0

    def registrar(self, detalle: str):
        self.movimientos = self.movimientos + 1
        logger.info("  [%s] %s", self.movimientos, detalle)

    def set_tasa(self, valor: float):
        if valor < 0:
            self.tasa = 0
        elif valor > 10:
            self.tasa = 10
        else:
            self.tasa = valor

    def get_estado(self) -> str:
        result = ""
        if self.saldo > 1000:
            result = "holgada"
        elif self.saldo > 0:
            result = "ajustada"
        else:
            result = "sin fondos"
        return result

    def create(self, a_titular: str, a_saldo: Decimal) -> "Cuenta":
        self.titular = a_titular
        self.saldo = a_saldo
        self.movimientos = 0
        self.tasa = 0.5
        logger.info("Cuenta abierta: %s", self.titular)
        return self

    def destroy(self):
        logger.info("Cuenta cerrada: %s", self.titular)

    def depositar(self, monto: Decimal):
        self.saldo = self.saldo + monto
        self.registrar(f"deposito {monto:.2f}")

    def retirar(self, monto: Decimal) -> bool:
        result = False
        if monto > self.saldo:
            self.registrar(f"retiro rechazado {monto:.2f}")
            result = False
            return result
        self.saldo = self.saldo - monto
        self.registrar(f"retiro {monto:.2f}")
        result = True
        return result

    def resumen(self) -> str:
        return self.titular + " saldo=" + format(self.saldo, ".2f") + " tasa=" + format(self.tasa, ".15g")


class CuentaAhorro(Cuenta):
    def __init__(self):
        super().__init__()
        self.meta = Decimal(0)

    def create(self, a_titular: str, a_saldo: Decimal, a_meta: Decimal) -> "CuentaAhorro":
        super().create(a_titular, a_saldo)
        self.meta = a_meta
        self.set_tasa(2.25)
        return self

    def resumen2(self) -> str:
        return f"{super().resumen()} meta={self.meta:.2f}"

    def faltante(self) -> Decimal:
        result = Decimal(0)
        if self.saldo >= self.meta:
            result = Decimal(0)
        else:
            result = self.meta - self.saldo
        return result


class Nodo:
    def __init__(self):
        self.valor = 0
        self.siguiente = None

    def create(self, a_valor: int) -> "Nodo":
        self.valor = a_valor
        self.siguiente = None
        return self


def main():
    global cuenta, ahorro, primero, actual, nuevo, suma, i
    cuenta = Cuenta().create("Ana Ruiz", Decimal("1000.50"))
    cuenta.depositar(Decimal("250.25"))
    if cuenta.retirar(Decimal(5000)):
        logger.info("Retiro aprobado")
    else:
        logger.info("Retiro denegado")
    cuenta.retirar(Decimal("100.10"))
    cuenta.titular = "Ana M. Ruiz"
    cuenta.set_tasa(99)
    logger.info("%s", cuenta.resumen())
    logger.info("Movimientos: %s", cuenta.movimientos)
    logger.info("Estado: %s", cuenta.get_estado())
    ahorro = CuentaAhorro().create("Luis Mora", Decimal(300), Decimal("800.75"))
    ahorro.depositar(Decimal("99.99"))
    logger.info("%s", ahorro.resumen2())
    logger.info("Faltante: %.2f", ahorro.faltante())
    ahorro.meta = Decimal(350)
    logger.info("Faltante: %.2f", ahorro.faltante())
    ahorro.depositar(Decimal(20))
    logger.info("Estado: %s / faltante %.2f", ahorro.get_estado(), ahorro.faltante())
    cuenta = ahorro
    logger.info("Alias: %s", cuenta.titular)
    primero = Nodo().create(10)
    actual = primero
    for i in range(2, 5):
        nuevo = Nodo().create(i * 10)
        actual.siguiente = nuevo
        actual = nuevo
    suma = 0
    actual = primero
    while actual is not None:
        suma += actual.valor
        actual = actual.siguiente
    logger.info("Suma de la lista: %s", suma)
    if primero.siguiente.siguiente.siguiente.siguiente is None:
        logger.info("Fin de la lista")
    if ahorro is not None:
        ahorro.destroy()


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
