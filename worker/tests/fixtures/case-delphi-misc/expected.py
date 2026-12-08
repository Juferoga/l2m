import logging
import math

logger = logging.getLogger(__name__)

s = ""
t = ""
n = 0
k = 0
x = 0.0
ok = False
c = ""
e = None


class DelphiException(Exception):
    def __init__(self):
        super().__init__()
        self.message = ""

    def create(self, msg: str) -> "DelphiException":
        self.message = msg
        return self


def swap(a: int, b: int):
    tmp = 0
    tmp = a
    a = b
    b = tmp


def fact(n2: int) -> int:
    result = 0
    if n2 <= 1:
        result = 1
    else:
        result = n2 * fact(n2 - 1)
    return result


def sign(v: int) -> int:
    result = 0
    result = 0
    if v > 0:
        return 1
    if v < 0:
        result = -1
        return result
    return result


def main():
    global s, t, n, k, x, ok, c, e
    s = "Hola"
    t = f"{s.upper()} {s[1:4]}"
    n = len(t)
    k = t.find("LA") + 1
    x = n / 4
    ok = _rtl_mod(n, 2) == 0 and k != 0
    c = s[0:1]
    logger.info("%s %s %.3f %s", s, n, x, str(ok).upper())
    if c >= "A" and c <= "Z" or c == "h":
        logger.info("Mayuscula")
    for n in range(10, 0, -1):
        if n == 5:
            continue
        if n == 2:
            break
        logger.info("%s", n)
    k = _rtl_div(int("42"), 5)
    logger.info("%s %s", fact(5), format(math.sqrt(16.0), ".15g"))
    logger.info("%d de %s: %.2f", k, s, x)
    swap(n, k)
    match sign(-3):
        case -1:
            logger.info("neg")
        case 0:
            logger.info("cero")
        case 1:
            logger.info("pos")
    try:
        k = _rtl_div(k, n)
    except DelphiException as caught:
        e = caught
        logger.info("Error")
    try:
        logger.info("cuerpo")
    finally:
        logger.info("fin")
    # TODO(legacy2modern): DELPHI-GOTO goto Fin


def _rtl_div(left, right):
    quotient = abs(left) // abs(right)
    return quotient if (left < 0) == (right < 0) else -quotient


def _rtl_mod(left, right):
    return left - right * _rtl_div(left, right)


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
