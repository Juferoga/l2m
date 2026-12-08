import abc
import logging

logger = logging.getLogger(__name__)

tarifa = None
montos = None
nombres = None
caja = None


class ITarifa(abc.ABC):
    @abc.abstractmethod
    def calcular(self, monto: int) -> int:
        result = 0
        raise NotImplementedError

    @abc.abstractmethod
    def nombre(self) -> str:
        result = ""
        raise NotImplementedError


class TarifaFija(ITarifa):
    def __init__(self):
        super().__init__()
        self.valor = 0

    def nombre(self) -> str:
        return "fija"

    def create(self, a_valor: int) -> "TarifaFija":
        self.valor = a_valor
        return self

    def calcular(self, monto: int) -> int:
        return monto + self.valor


class TarifaPorcentual(ITarifa):
    def __init__(self):
        super().__init__()
        self.porcentaje = 0

    def create(self, a_porcentaje: int) -> "TarifaPorcentual":
        self.porcentaje = a_porcentaje
        return self

    def calcular(self, monto: int) -> int:
        return monto + _rtl_div(monto * self.porcentaje, 100)

    def nombre(self) -> str:
        return f"porcentual {self.porcentaje}%"


class ParInteger:
    def __init__(self):
        self.primero = 0
        self.segundo = 0

    def create(self, a_primero: int, a_segundo: int) -> "ParInteger":
        self.primero = a_primero
        self.segundo = a_segundo
        return self

    def primero2(self) -> int:
        return self.primero

    def segundo2(self) -> int:
        return self.segundo

    def intercambiar(self):
        temporal = 0
        temporal = self.primero
        self.primero = self.segundo
        self.segundo = temporal


class ParString:
    def __init__(self):
        self.primero = ""
        self.segundo = ""

    def create(self, a_primero: str, a_segundo: str) -> "ParString":
        self.primero = a_primero
        self.segundo = a_segundo
        return self

    def primero2(self) -> str:
        return self.primero

    def segundo2(self) -> str:
        return self.segundo

    def intercambiar(self):
        temporal = ""
        temporal = self.primero
        self.primero = self.segundo
        self.segundo = temporal


class CajaDouble:
    def __init__(self):
        self.valor = 0.0
        self.usos = 0

    def guardar(self, a_valor: float):
        self.valor = a_valor
        self.usos = self.usos + 1

    def sacar(self) -> float:
        return self.valor


def aplicar(tarifa2: "ITarifa", monto: int) -> str:
    return f"{tarifa2.nombre()}: {tarifa2.calcular(monto)}"


def main():
    global tarifa, montos, nombres, caja
    tarifa = TarifaFija().create(1500)
    logger.info("%s", aplicar(tarifa, 20000))
    tarifa = TarifaPorcentual().create(19)
    logger.info("%s", aplicar(tarifa, 20000))
    logger.info("%s", tarifa.nombre())
    montos = ParInteger().create(120, 45)
    logger.info("Par: %s y %s", montos.primero2(), montos.segundo2())
    montos.intercambiar()
    logger.info("Intercambiado: %s y %s", montos.primero2(), montos.segundo2())
    logger.info("Suma: %s", montos.primero2() + montos.segundo2())
    nombres = ParString().create("ana", "luis")
    nombres.intercambiar()
    logger.info("%s antes que %s", nombres.primero2(), nombres.segundo2())
    caja = CajaDouble()
    caja.guardar(12.5)
    caja.guardar(caja.sacar() * 2)
    logger.info("Caja: %s en %s usos", format(caja.sacar(), ".15g"), caja.usos)


def _rtl_div(left, right):
    quotient = abs(left) // abs(right)
    return quotient if (left < 0) == (right < 0) else -quotient


def _rtl_mod(left, right):
    return left - right * _rtl_div(left, right)


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
