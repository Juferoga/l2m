import logging
from decimal import ROUND_DOWN, ROUND_HALF_UP, Decimal, localcontext

logger = logging.getLogger(__name__)

BASE_FEE = 15000


def monthly_payment(principal: Decimal, months: int) -> Decimal:
    result = Decimal(0)
    with localcontext(prec=82):
        if months <= 0:
            return 0
        result = (dec_div(principal, months, 42) + BASE_FEE).quantize(Decimal("0.0001"), rounding=ROUND_HALF_UP)
        return result


def is_eligible(score: int) -> bool:
    return score >= 650 and score <= 850


def dec_div(left, right, scale):
    with localcontext(prec=scale + 40, rounding=ROUND_DOWN):
        return (Decimal(left) / right).quantize(Decimal(1).scaleb(-scale))
