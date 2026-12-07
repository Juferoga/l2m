import logging

logger = logging.getLogger(__name__)

ws_nombre = "ANA       "
ws_apellido = "RUIZ      "
ws_salida = "                    "
ws_csv = "uno,dos     "
ws_p1 = "      "
ws_p2 = "      "
l2m_texto = ""
l2m_posicion = 0
l2m_largo = 0
l2m_desborde = False
l2m_resto = ""


def main():
    global ws_salida, ws_p1, ws_p2, l2m_texto, l2m_posicion, l2m_largo, l2m_desborde, l2m_resto
    l2m_texto = ""
    l2m_desborde = False
    l2m_posicion = ws_nombre.find(" ") + 1
    if l2m_posicion > 0:
        l2m_texto += ws_nombre[0:l2m_posicion - 1]
    else:
        l2m_texto += ws_nombre
    l2m_texto += "-"
    l2m_posicion = ws_apellido.find(" ") + 1
    if l2m_posicion > 0:
        l2m_texto += ws_apellido[0:l2m_posicion - 1]
    else:
        l2m_texto += ws_apellido
    l2m_largo = len(l2m_texto)
    if l2m_largo > 20:
        l2m_largo = 20
        l2m_desborde = True
    ws_salida = l2m_texto[0:l2m_largo] + ws_salida[l2m_largo:l2m_largo + (20 - l2m_largo)]
    if l2m_desborde:
        logger.info("DESBORDE")
    l2m_resto = ws_csv
    if len(l2m_resto) > 0:
        l2m_posicion = l2m_resto.find(",") + 1
        if l2m_posicion > 0:
            ws_p1 = l2m_resto[0:l2m_posicion - 1][:6].ljust(6)
            l2m_resto = l2m_resto[l2m_posicion:l2m_posicion + (len(l2m_resto) - (l2m_posicion + 1) + 1)]
        else:
            ws_p1 = l2m_resto[:6].ljust(6)
            l2m_resto = ""
    if len(l2m_resto) > 0:
        l2m_posicion = l2m_resto.find(",") + 1
        if l2m_posicion > 0:
            ws_p2 = l2m_resto[0:l2m_posicion - 1][:6].ljust(6)
            l2m_resto = l2m_resto[l2m_posicion:l2m_posicion + (len(l2m_resto) - (l2m_posicion + 1) + 1)]
        else:
            ws_p2 = l2m_resto[:6].ljust(6)
            l2m_resto = ""
    logger.info("%s|%s|%s", ws_salida, ws_p1, ws_p2)


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
