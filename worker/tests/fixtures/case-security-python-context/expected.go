package main

import (
	"log"
	"math/big"
	"strings"
)

var localcontext = 5
var decDivValue = 5
var wsAmt int64 = 10_25
var wsT int64

func mainPara() {
	wsT = fitPic(roundDiv(decQuo(big.NewInt(wsAmt), big.NewInt(7), 38), pow10(38)), 9, false)
	log.Printf("%s%s%s", fmtPic(big.NewInt(wsT), 7, 2, false), fmtPic(big.NewInt(int64(localcontext)), 4, 0, false), fmtPic(big.NewInt(int64(decDivValue)), 4, 0, false))
}

func main() {
	log.SetFlags(0)
	mainPara()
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
