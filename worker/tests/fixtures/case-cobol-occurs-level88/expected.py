import logging
from decimal import ROUND_DOWN, Decimal, localcontext

logger = logging.getLogger(__name__)

ws_total_pedidos = 6
ws_i = 0
ws_codigo = [""] * 6
ws_canal = [""] * 6
ws_prioridad = [0] * 6
ws_cantidad = [0] * 6
ws_precio = [Decimal(0)] * 6
ws_importe = [Decimal(0)] * 6
ws_estado = [""] * 6
ws_aceptados = 0
ws_rechazados = 0
ws_urgentes = 0
ws_unidades_web = 0
ws_unidades_tienda = 0
ws_total = Decimal(0)
ws_recargo = Decimal(0)
ws_motivo = "                    "


def principal():
    global ws_i
    cargar()
    for ws_i in range(1, ws_total_pedidos + 1):
        procesar()
    resumen()


def cargar():
    global ws_i, ws_codigo, ws_canal, ws_prioridad, ws_cantidad, ws_precio, ws_importe, ws_estado
    ws_codigo[0] = "P001"
    ws_canal[0] = "W"
    ws_prioridad[0] = 2
    ws_cantidad[0] = 3
    ws_precio[0] = Decimal("1250.50")
    ws_codigo[1] = "P002"
    ws_canal[1] = "T"
    ws_prioridad[1] = 5
    ws_cantidad[1] = 10
    ws_precio[1] = Decimal("200.00")
    ws_codigo[2] = "P003"
    ws_canal[2] = "K"
    ws_prioridad[2] = 1
    ws_cantidad[2] = 4
    ws_precio[2] = Decimal("99.50")
    ws_codigo[3] = "P004"
    ws_canal[3] = "W"
    ws_prioridad[3] = 4
    ws_cantidad[3] = 0
    ws_precio[3] = Decimal("80.00")
    ws_codigo[4] = "P005"
    ws_canal[4] = "X"
    ws_prioridad[4] = 2
    ws_cantidad[4] = 2
    ws_precio[4] = Decimal("10.00")
    ws_codigo[5] = "P006"
    ws_canal[5] = "W"
    ws_prioridad[5] = 9
    ws_cantidad[5] = 500
    ws_precio[5] = Decimal("9999.99")
    for ws_i in range(1, ws_total_pedidos + 1):
        ws_estado[ws_i - 1] = "P"
        ws_importe[ws_i - 1] = Decimal(0)


def procesar():
    global ws_importe, ws_estado, ws_aceptados, ws_urgentes, ws_unidades_web, ws_unidades_tienda, ws_total, ws_recargo, ws_motivo
    with localcontext(prec=80):
        if ws_cantidad[ws_i - 1] == 0:
            ws_motivo = "SIN CANTIDAD        "
            rechazar()
            return
        if not (ws_canal[ws_i - 1] == "W" or (ws_canal[ws_i - 1] == "T" or ws_canal[ws_i - 1] == "K")):
            ws_motivo = "CANAL INVALIDO      "
            rechazar()
            return
        if ws_cantidad[ws_i - 1] * ws_precio[ws_i - 1] < 1000000 and ws_cantidad[ws_i - 1] * ws_precio[ws_i - 1] > -1000000:
            ws_importe[ws_i - 1] = fit_pic(ws_cantidad[ws_i - 1] * ws_precio[ws_i - 1], 6)
        else:
            ws_motivo = "DESBORDE            "
            rechazar()
            return
        if ws_canal[ws_i - 1] == "W":
            ws_unidades_web = fit_pic(ws_unidades_web + ws_cantidad[ws_i - 1], 5)
        elif ws_canal[ws_i - 1] == "T" or ws_canal[ws_i - 1] == "K":
            ws_unidades_tienda = fit_pic(ws_unidades_tienda + ws_cantidad[ws_i - 1], 5)
        else:
            logger.info("CANAL SIN CLASIFICAR")
        if ws_prioridad[ws_i - 1] >= 1 and ws_prioridad[ws_i - 1] <= 3:
            ws_urgentes = fit_pic(ws_urgentes + 1, 3)
            ws_recargo = fit_pic((ws_recargo + dec_div(ws_importe[ws_i - 1] * 2, 100, 40)).quantize(Decimal("0.01"), rounding=ROUND_DOWN), 6)
        ws_total = fit_pic(ws_total + ws_importe[ws_i - 1], 8)
        ws_estado[ws_i - 1] = "S"
        ws_aceptados = fit_pic(ws_aceptados + 1, 3)
        logger.info("PEDIDO %s IMPORTE %s", ws_codigo[ws_i - 1], format_pic(ws_importe[ws_i - 1], 6, 2))


def rechazar():
    global ws_estado, ws_rechazados
    ws_estado[ws_i - 1] = "N"
    ws_rechazados = fit_pic(ws_rechazados + 1, 3)
    logger.info("RECHAZADO %s %s", ws_codigo[ws_i - 1], ws_motivo.strip())


def resumen():
    global ws_i
    for ws_i in range(1, ws_total_pedidos + 1):
        if ws_estado[ws_i - 1] == "S":
            logger.info("%s OK", ws_codigo[ws_i - 1])
        elif ws_estado[ws_i - 1] == "N":
            logger.info("%s RECHAZADO", ws_codigo[ws_i - 1])
        else:
            logger.info("%s PENDIENTE", ws_codigo[ws_i - 1])
    logger.info("ACEPTADOS: %s", format_pic(ws_aceptados, 3, 0))
    logger.info("RECHAZADOS: %s", format_pic(ws_rechazados, 3, 0))
    logger.info("URGENTES: %s", format_pic(ws_urgentes, 3, 0))
    logger.info("UNIDADES WEB: %s", format_pic(ws_unidades_web, 5, 0))
    logger.info("UNIDADES TIENDA: %s", format_pic(ws_unidades_tienda, 5, 0))
    logger.info("TOTAL: %s", format_pic(ws_total, 8, 2))
    logger.info("RECARGO: %s", format_pic(ws_recargo, 6, 2))


def main():
    principal()


def dec_div(left, right, scale):
    with localcontext(prec=scale + 40, rounding=ROUND_DOWN):
        return (Decimal(left) / right).quantize(Decimal(1).scaleb(-scale))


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
