import abc
import logging

logger = logging.getLogger(__name__)

c = None


class IFigura(abc.ABC):
    @abc.abstractmethod
    def area(self) -> int:
        result = 0
        raise NotImplementedError


class Contador:
    def __init__(self):
        self.valor = 0

    def create(self, inicial: int) -> "Contador":
        self.valor = inicial
        return self

    def sumar(self, n: int):
        self.valor = self.valor + n

    def sumar2(self, n: int, m: int):
        self.valor = self.valor + n + m

    def valor2(self) -> int:
        return self.valor


def contador_nuevo() -> "Contador":
    return Contador().create(0)


def main():
    global c
    c = Contador().create(10)
    c.sumar(5)
    logger.info("%s", c.valor2())


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
