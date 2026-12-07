package main

import (
	"log"
	"math/big"
	"strings"
)

var wsTotalPedidos = 6
var wsI = 0
var wsCodigo [6]string
var wsCanal [6]string
var wsPrioridad [6]int
var wsCantidad [6]int
var wsPrecio [6]int64
var wsImporte [6]int64
var wsEstado [6]string
var wsAceptados = 0
var wsRechazados = 0
var wsUrgentes = 0
var wsUnidadesWeb = 0
var wsUnidadesTienda = 0
var wsTotal int64 = 0
var wsRecargo int64 = 0
var wsMotivo = "                    "

func principal() {
	cargar()
	for wsI = 1; wsI <= wsTotalPedidos; wsI++ {
		procesar()
	}
	resumen()
}

func cargar() {
	wsCodigo[0] = "P001"
	wsCanal[0] = "W"
	wsPrioridad[0] = 2
	wsCantidad[0] = 3
	wsPrecio[0] = 1250_50
	wsCodigo[1] = "P002"
	wsCanal[1] = "T"
	wsPrioridad[1] = 5
	wsCantidad[1] = 10
	wsPrecio[1] = 200_00
	wsCodigo[2] = "P003"
	wsCanal[2] = "K"
	wsPrioridad[2] = 1
	wsCantidad[2] = 4
	wsPrecio[2] = 99_50
	wsCodigo[3] = "P004"
	wsCanal[3] = "W"
	wsPrioridad[3] = 4
	wsCantidad[3] = 0
	wsPrecio[3] = 80_00
	wsCodigo[4] = "P005"
	wsCanal[4] = "X"
	wsPrioridad[4] = 2
	wsCantidad[4] = 2
	wsPrecio[4] = 10_00
	wsCodigo[5] = "P006"
	wsCanal[5] = "W"
	wsPrioridad[5] = 9
	wsCantidad[5] = 500
	wsPrecio[5] = 9999_99
	for wsI = 1; wsI <= wsTotalPedidos; wsI++ {
		wsEstado[wsI-1] = "P"
		wsImporte[wsI-1] = 0
	}
}

func procesar() {
	if wsCantidad[wsI-1] == 0 {
		wsMotivo = "SIN CANTIDAD        "
		rechazar()
		return
	}
	if !(wsCanal[wsI-1] == "W" || (wsCanal[wsI-1] == "T" || wsCanal[wsI-1] == "K")) {
		wsMotivo = "CANAL INVALIDO      "
		rechazar()
		return
	}
	if decMul(big.NewInt(int64(wsCantidad[wsI-1])), big.NewInt(wsPrecio[wsI-1])).Cmp(big.NewInt(1000000_00)) < 0 && decMul(big.NewInt(int64(wsCantidad[wsI-1])), big.NewInt(wsPrecio[wsI-1])).Cmp(big.NewInt(-1000000_00)) > 0 {
		wsImporte[wsI-1] = fitPic(decMul(big.NewInt(int64(wsCantidad[wsI-1])), big.NewInt(wsPrecio[wsI-1])), 8, false)
	} else {
		wsMotivo = "DESBORDE            "
		rechazar()
		return
	}
	switch {
	case wsCanal[wsI-1] == "W":
		wsUnidadesWeb = fitInt(wsUnidadesWeb+wsCantidad[wsI-1], 5, false)
	case wsCanal[wsI-1] == "T" || wsCanal[wsI-1] == "K":
		wsUnidadesTienda = fitInt(wsUnidadesTienda+wsCantidad[wsI-1], 5, false)
	default:
		log.Println("CANAL SIN CLASIFICAR")
	}
	if wsPrioridad[wsI-1] >= 1 && wsPrioridad[wsI-1] <= 3 {
		wsUrgentes = fitInt(wsUrgentes+1, 3, false)
		wsRecargo = fitPic(decDiv(decAdd(decMul(big.NewInt(wsRecargo), pow10(38)), decQuo(decMul(big.NewInt(wsImporte[wsI-1]), big.NewInt(2)), big.NewInt(100), 38)), pow10(38)), 8, false)
	}
	wsTotal = fitPic(decAdd(big.NewInt(wsTotal), big.NewInt(wsImporte[wsI-1])), 10, false)
	wsEstado[wsI-1] = "S"
	wsAceptados = fitInt(wsAceptados+1, 3, false)
	log.Printf("PEDIDO %s IMPORTE %s", wsCodigo[wsI-1], fmtPic(big.NewInt(wsImporte[wsI-1]), 6, 2, false))
}

func rechazar() {
	wsEstado[wsI-1] = "N"
	wsRechazados = fitInt(wsRechazados+1, 3, false)
	log.Printf("RECHAZADO %s %s", wsCodigo[wsI-1], strings.TrimSpace(wsMotivo))
}

func resumen() {
	for wsI = 1; wsI <= wsTotalPedidos; wsI++ {
		switch {
		case wsEstado[wsI-1] == "S":
			log.Printf("%s OK", wsCodigo[wsI-1])
		case wsEstado[wsI-1] == "N":
			log.Printf("%s RECHAZADO", wsCodigo[wsI-1])
		default:
			log.Printf("%s PENDIENTE", wsCodigo[wsI-1])
		}
	}
	log.Printf("ACEPTADOS: %s", fmtPic(big.NewInt(int64(wsAceptados)), 3, 0, false))
	log.Printf("RECHAZADOS: %s", fmtPic(big.NewInt(int64(wsRechazados)), 3, 0, false))
	log.Printf("URGENTES: %s", fmtPic(big.NewInt(int64(wsUrgentes)), 3, 0, false))
	log.Printf("UNIDADES WEB: %s", fmtPic(big.NewInt(int64(wsUnidadesWeb)), 5, 0, false))
	log.Printf("UNIDADES TIENDA: %s", fmtPic(big.NewInt(int64(wsUnidadesTienda)), 5, 0, false))
	log.Printf("TOTAL: %s", fmtPic(big.NewInt(wsTotal), 8, 2, false))
	log.Printf("RECARGO: %s", fmtPic(big.NewInt(wsRecargo), 6, 2, false))
}

func main() {
	log.SetFlags(0)
	principal()
}

func decAdd(left, right *big.Int) *big.Int {
	return new(big.Int).Add(left, right)
}

func decMul(left, right *big.Int) *big.Int {
	return new(big.Int).Mul(left, right)
}

func decDiv(left, right *big.Int) *big.Int {
	if right.Sign() == 0 {
		panic("división decimal por cero")
	}
	return new(big.Int).Quo(left, right)
}

func decQuo(left, right *big.Int, shift int64) *big.Int {
	return decDiv(new(big.Int).Mul(left, pow10(shift)), right)
}

func pow10(exponent int64) *big.Int {
	return new(big.Int).Exp(big.NewInt(10), big.NewInt(exponent), nil)
}

func narrow(value *big.Int) int64 {
	if !value.IsInt64() {
		panic("desbordamiento decimal: el valor no cabe en int64")
	}
	return value.Int64()
}

func fitPic(value *big.Int, width int64, signed bool) int64 {
	kept := new(big.Int).Rem(new(big.Int).Abs(value), pow10(width))
	if signed && value.Sign() < 0 {
		kept.Neg(kept)
	}
	return narrow(kept)
}

func fitInt(value, width int, signed bool) int {
	limit := 1
	for range width {
		limit *= 10
	}
	kept := value % limit
	if kept < 0 && !signed {
		kept = -kept
	}
	return kept
}

func fmtPic(value *big.Int, digits, scale int, signed bool) string {
	sign := "+"
	if value.Sign() < 0 {
		sign = "-"
	}
	width := digits + scale
	text := new(big.Int).Abs(value).String()
	if len(text) < width {
		text = strings.Repeat("0", width-len(text)) + text
	}
	text = text[len(text)-width:]
	if scale > 0 {
		text = text[:digits] + "." + text[digits:]
	}
	if signed {
		return sign + text
	}
	return text
}
