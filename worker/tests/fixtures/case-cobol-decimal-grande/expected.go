package main

import (
	"log"
	"math/big"
	"strings"
)

var wsCapital int64 = 987654321012345_67
var wsTasa int64 = 123457
var wsInteres int64 = 0
var wsInteresT int64 = 0
var wsCuota int64 = 0
var wsParte int64 = 0
var wsFactor int64 = 1_07
var wsSaldo int64 = 0
var wsTotal int64 = 0

func main() {
	log.SetFlags(0)
	wsInteres = fitPic(roundDiv(decMul(big.NewInt(wsCapital), big.NewInt(wsTasa)), big.NewInt(1000000)), 17, false)
	log.Printf("INTERES: %s", fmtPic(big.NewInt(wsInteres), 15, 2, false))
	wsInteresT = fitPic(decDiv(decMul(big.NewInt(wsCapital), big.NewInt(wsTasa)), big.NewInt(1000000)), 17, false)
	log.Printf("INTERES TRUNCADO: %s", fmtPic(big.NewInt(wsInteresT), 15, 2, false))
	wsCuota = fitPic(roundDiv(decQuo(decQuo(decQuo(big.NewInt(wsCapital), big.NewInt(7), 38), big.NewInt(3), 38), big.NewInt(11), 38), pow10(112)), 17, false)
	log.Printf("CUOTA: %s", fmtPic(big.NewInt(wsCuota), 13, 4, false))
	wsCuota = fitPic(decDiv(decQuo(decQuo(big.NewInt(wsCapital), big.NewInt(wsFactor), 38), big.NewInt(12), 38), pow10(72)), 17, false)
	log.Printf("CUOTA TRUNCADA: %s", fmtPic(big.NewInt(wsCuota), 13, 4, false))
	wsParte = fitPic(roundDiv(decQuo(decMul(decQuo(big.NewInt(wsCapital), big.NewInt(3), 38), big.NewInt(7)), big.NewInt(11), 38), pow10(74)), 17, false)
	log.Printf("PARTE: %s", fmtPic(big.NewInt(wsParte), 13, 4, false))
	wsParte = fitPic(decDiv(decQuo(decQuo(decQuo(big.NewInt(wsInteres), big.NewInt(9), 38), big.NewInt(1_5), 38), big.NewInt(360), 38), pow10(110)), 17, false)
	log.Printf("PARTE DIARIA: %s", fmtPic(big.NewInt(wsParte), 13, 4, false))
	wsSaldo = narrow(decSub(big.NewInt(wsInteres), big.NewInt(wsCapital)))
	log.Printf("SALDO: %s", fmtPic(big.NewInt(wsSaldo), 15, 2, true))
	wsTotal = fitPic(roundDiv(decAdd(decMul(decMul(big.NewInt(wsCapital), big.NewInt(wsTasa)), big.NewInt(wsFactor)), decMul(big.NewInt(wsCapital), big.NewInt(100000000))), big.NewInt(100000000)), 18, false)
	log.Printf("TOTAL: %s", fmtPic(big.NewInt(wsTotal), 16, 2, false))
}

func decAdd(left, right *big.Int) *big.Int {
	return new(big.Int).Add(left, right)
}

func decSub(left, right *big.Int) *big.Int {
	return new(big.Int).Sub(left, right)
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
