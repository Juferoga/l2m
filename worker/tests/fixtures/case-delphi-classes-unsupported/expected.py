import abc
import logging

logger = logging.getLogger(__name__)

# TODO(legacy2modern): DELPHI-UNKNOWN procedure TContador.Sumar(N : Integer);
# TODO(legacy2modern): DELPHI-UNKNOWN procedure TContador.Sumar(N, M : Integer);
# TODO(legacy2modern): DELPHI-CLASS class function TContador.Nuevo : TContador;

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

    def valor2(self) -> int:
        return self.valor


def main():
    global c
    c = Contador().create(10)
    # TODO(legacy2modern): DELPHI-UNKNOWN C.Sumar(5)
    logger.info("%s", c.valor2())


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
