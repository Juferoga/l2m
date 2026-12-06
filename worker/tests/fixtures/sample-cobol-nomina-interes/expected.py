import logging
from decimal import ROUND_HALF_UP, Decimal, localcontext

logger = logging.getLogger(__name__)

ws_employee_name = "ANA PRUEBA                    "
ws_base_salary = Decimal("2500000.00")
ws_overtime_hours = 12
ws_hour_rate = Decimal("15625.50")
ws_gross_pay = Decimal(0)
ws_deduction = Decimal(0)
ws_net_pay = Decimal(0)
ws_category = 2
ws_principal = Decimal("1000000.00")
ws_rate = Decimal("0.0125")
ws_month = 0
ws_interest = Decimal(0)


def main_proc():
    payroll()
    interest()
    logger.info("PROCESO TERMINADO")


def payroll():
    global ws_gross_pay, ws_deduction, ws_net_pay
    with localcontext(prec=46):
        ws_gross_pay = ws_base_salary + ws_overtime_hours * ws_hour_rate
        if ws_category == 1:
            ws_deduction = Decimal(50000)
        elif ws_category >= 2 and ws_category <= 3:
            ws_deduction = Decimal(120000)
        else:
            ws_deduction = Decimal(0)
        ws_net_pay = fit_pic(ws_gross_pay - ws_deduction, 9)
        if ws_category == 2 or ws_category == 3:
            logger.info("EMPLEADO SENIOR: %s", ws_employee_name)
        logger.info("NETO A PAGAR: %s", format_pic(ws_net_pay, 9, 2))


def interest():
    global ws_principal, ws_month, ws_interest
    with localcontext(prec=46):
        for ws_month in range(1, 13):
            ws_interest = fit_pic((ws_principal * ws_rate).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP), 7)
            ws_principal = fit_pic(ws_principal + ws_interest, 9)
        logger.info("SALDO FINAL: %s", format_pic(ws_principal, 9, 2))


def main():
    main_proc()


def fit_pic(value, digits, signed=False):
    kept = abs(value) % 10**digits
    return -kept if signed and value < 0 else kept


def format_pic(value, digits, scale, signed=False):
    scaled = int(Decimal(value).scaleb(scale))
    text = str(abs(scaled)).zfill(digits + scale)[-(digits + scale):]
    if scale:
        text = f"{text[:digits]}.{text[digits:]}"
    if signed:
        return ("-" if scaled < 0 else "+") + text
    return text


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
