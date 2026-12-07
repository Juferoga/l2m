import logging

logger = logging.getLogger(__name__)

PI3 = 3.14

figuras = [None] * 4
operaciones = [None] * 2
total = 0.0
i = 0


class Figura:
    def __init__(self):
        self.nombre = ""
        self.escala = 0

    def create(self, a_nombre: str) -> "Figura":
        self.nombre = a_nombre
        self.escala = 1
        return self

    def destroy(self):
        logger.info("Destruyendo %s", self.nombre)

    def area(self) -> float:
        return 0

    def perimetro(self) -> float:
        return 0

    def describir(self) -> str:
        return f"{self.nombre} area={self.area():.2f} perimetro={self.perimetro():.2f}"

    def escalar(self, factor: int):
        self.escala = self.escala * factor

    def linea(self) -> str:
        return f"* {self.describir()} (x{self.escala})"


class Rectangulo(Figura):
    def __init__(self):
        super().__init__()
        self.ancho = 0.0
        self.alto = 0.0

    def create(self, a_ancho: float, a_alto: float) -> "Rectangulo":
        super().create("Rectangulo")
        self.ancho = a_ancho
        self.alto = a_alto
        return self

    def area(self) -> float:
        return self.ancho * self.alto

    def perimetro(self) -> float:
        return 2 * (self.ancho + self.alto)

    def escalar(self, factor: int):
        super().escalar(factor)
        self.ancho = self.ancho * factor
        self.alto = self.alto * factor


class Cuadrado(Rectangulo):
    def create(self, a_lado: float) -> "Cuadrado":
        super().create(a_lado, a_lado)
        self.nombre = "Cuadrado"
        return self

    def describir(self) -> str:
        return f"Cuadrado especial: {super().describir()}"


class Circulo(Figura):
    def __init__(self):
        super().__init__()
        self.radio = 0

    def create(self, a_radio: int) -> "Circulo":
        super().create("Circulo")
        self.radio = a_radio
        return self

    def area(self) -> float:
        return PI3 * self.radio * self.radio

    def perimetro(self) -> float:
        return 2 * PI3 * self.radio

    def describir(self) -> str:
        return f"Circulo r={self.radio} {super().describir()}"

    def escalar(self, factor: int):
        super().escalar(factor)
        self.radio = self.radio * factor


class Operacion:
    def aplicar(self, a: int, b: int) -> int:
        result = 0
        raise NotImplementedError

    def nombre(self) -> str:
        result = ""
        raise NotImplementedError

    def informe(self, a: int, b: int) -> str:
        return f"{self.nombre()}({a}, {b}) = {self.aplicar(a, b)}"


class Suma(Operacion):
    def aplicar(self, a: int, b: int) -> int:
        return a + b

    def nombre(self) -> str:
        return "suma"


class Resta(Operacion):
    def aplicar(self, a: int, b: int) -> int:
        return a - b

    def nombre(self) -> str:
        return "resta"


def mostrar(f: "Figura"):
    logger.info("%s", f.linea())


def main():
    global figuras, operaciones, total, i
    figuras[0] = Rectangulo().create(3, 4.5)
    figuras[1] = Cuadrado().create(2)
    figuras[2] = Circulo().create(5)
    figuras[3] = Figura().create("Generica")
    total = 0
    for i in range(1, 4):
        mostrar(figuras[i - 1])
        total = total + figuras[i - 1].area()
    logger.info("Area total: %.2f", total)
    for i in range(1, 4):
        figuras[i - 1].escalar(2)
    logger.info("Despues de escalar")
    for i in range(1, 5):
        logger.info("%s", figuras[i - 1].describir())
    logger.info("Escala del circulo: %s", figuras[3 - 1].escala)
    for i in range(1, 5):
        if figuras[i - 1] is not None:
            figuras[i - 1].destroy()
    operaciones[0] = Suma()
    operaciones[1] = Resta()
    for i in range(1, 3):
        logger.info("%s", operaciones[i - 1].informe(10, 4))


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
