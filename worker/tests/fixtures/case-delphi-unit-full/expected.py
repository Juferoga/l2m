import logging

logger = logging.getLogger(__name__)

ROJO = 0
VERDE = 1
AZUL = 2

calls = 0


def clamp(value: int, low: int, high: int) -> int:
    global calls
    result = 0
    calls += 1
    if value < low:
        result = low
    elif value > high:
        result = high
    else:
        result = value
    return result


def show(color: int):
    if color == ROJO:
        logger.info("rojo")
    elif color == VERDE:
        logger.info("verde")
    else:
        logger.info("otro")


def helper() -> int:
    return calls * 2


def initialize():
    global calls
    calls = 0
