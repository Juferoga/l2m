package main

import (
	"log"
	"math/big"
	"strings"
)

var wsA = 10
var wsB = 3
var wsQ int
var wsR int
var wsAvg int64
var wsName = "                    "
var wsFlag = "N"
var wsItem [5]int
var wsI int
var wsCount = 0
var wsCode = "B1"

func mainPara() int {
	wsQ = fitInt(wsA/wsB, 5, false)
	wsR = fitInt(wsA-wsQ*wsB, 5, false)
	wsAvg = fitPic(roundDiv(decQuo(big.NewInt(int64(wsA)), big.NewInt(int64(wsB)), 38), pow10(36)), 7, false)
	wsA = fitInt(wsA*2, 5, true)
	wsCount = fitInt(wsCount+3, 3, false)
	wsCount = fitInt(wsCount-1, 3, false)
	wsAvg = fitPic(decDiv(decQuo(big.NewInt(int64(wsA+wsB)), big.NewInt(2), 38), pow10(36)), 7, false)
	wsName = "ANA                 "
	wsFlag = "Y"
	if wsFlag == "Y" && wsA > 5 || wsB == 3 {
		log.Printf("SI %s", wsName)
	}
	if wsA != 0 && wsFlag != "N" {
		log.Printf("A=%s", fmtPic(big.NewInt(int64(wsA)), 5, 0, true))
	}
	for wsI = 1; wsI <= 5; wsI++ {
		wsItem[wsI-1] = wsI
		wsCount = fitInt(wsCount+wsItem[wsI-1], 3, false)
	}
	for range 3 {
		log.Println("VUELTA")
	}
	for wsCount >= 10 {
		wsCount = fitInt(wsCount-10, 3, false)
	}
	switch {
	case wsA > 100:
		log.Println("GRANDE")
	case wsA > 10 && wsB < 5:
		log.Println("MEDIO")
	default:
		log.Println("PEQUENO")
	}
	switch wsCode {
	case "A1", "B1":
		log.Println("CODIGO AB")
	}
	if isNumeric(wsName) {
		log.Println("NUMERICO")
	}
	wsName = "                    "
	wsCount = 0
	flujo(1, 2)
	log.Printf("FIN %s", fmtPic(big.NewInt(int64(wsCount)), 3, 0, false))
	return -2
}

func subPara() int {
	if wsCount > 0 {
		return 2
	}
	log.Println("SUB")
	return -1
}

func subExit() int {
	return -1
}

func flujo(inicio int, fin int) {
	var actual int
	var siguiente int
	actual = inicio
	for actual >= 0 {
		siguiente = -1
		switch actual {
		case 0:
			siguiente = mainPara()
		case 1:
			siguiente = subPara()
		case 2:
			siguiente = subExit()
		}
		if siguiente == -2 {
			return
		} else if siguiente >= 0 {
			actual = siguiente
		} else if actual == fin || actual >= 2 {
			return
		} else {
			actual++
		}
	}
}

func main() {
	log.SetFlags(0)
	flujo(0, 2)
}

func isNumeric(text string) bool {
	if text == "" {
		return false
	}
	for _, ch := range text {
		if ch < '0' || ch > '9' {
			return false
		}
	}
	return true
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

func roundDiv(value, divisor *big.Int) *big.Int {
	half := new(big.Int).Quo(divisor, big.NewInt(2))
	if value.Sign() < 0 {
		half.Neg(half)
	}
	return decDiv(new(big.Int).Add(value, half), divisor)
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
