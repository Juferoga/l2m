import logging
from decimal import ROUND_HALF_UP, Decimal, localcontext

logger = logging.getLogger(__name__)

MAX_ITEMS = 5
TAX_RATE = 0.19

prices = [Decimal(0)] * 5
stock = [0] * 5
i = 0
total = 0
amount = Decimal(0)
level = ""


def item_value(price: Decimal, qty: int) -> Decimal:
    with localcontext(prec=46):
        return price * qty


def classify(units: int) -> str:
    result = ""
    if units == 0:
        result = "AGOTADO"
    elif units >= 1 and units <= 10:
        result = "BAJO"
    elif units == 11 or units == 12 or units == 13 or units == 14 or units == 15:
        result = "MEDIO"
    else:
        result = "ALTO"
    return result


def report(name: str, value: Decimal):
    logger.info("%s: %.2f", name, value)


def main():
    global prices, stock, i, total, amount, level
    with localcontext(prec=46):
        for i in range(1, MAX_ITEMS + 1):
            prices[i - 1] = Decimal(str(1250.50 * i)).quantize(Decimal("0.0001"), rounding=ROUND_HALF_UP)
            stock[i - 1] = i * 4
        total = 0
        amount = Decimal(0)
        i = 1
        while i <= MAX_ITEMS:
            amount = amount + item_value(prices[i - 1], stock[i - 1])
            total += stock[i - 1]
            i += 1
        while True:
            i -= 1
            if i <= 1:
                break
        level = classify(total)
        logger.info("Unidades: %d (%s)", total, level)
        report("Valor inventario", amount)
        if amount > 50000:
            logger.info("Inventario alto con impuesto: %.2f", amount * Decimal(str(1 + TAX_RATE)))
        else:
            logger.info("Inventario normal")


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
