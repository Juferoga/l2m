package main

import (
	"log"
	"math/big"
	"strings"
)

var roundDivValue = 5
var fmtPicValue = 6
var fitPicValue = 6
var formatScaledValue = 6
var roundHalfEven = 6
var scaleFloatValue = 6
var decAddValue = 6
var pow10Value = 6
var bigValue = 6
var strconvValue = 6
var stringsValue = 6
var self = 6
var locale = 6
var decimal = 6
var roundHalfEvenX = 6
var wsAmt int64 = 10_25
var wsEd string
var wsT int64

func editarWsEd(valor int64) string {
	var digitos string
	var result string
	digitos = fmtPic(big.NewInt(valor), 4, 2, false)
	result = ""
	if digitos[0:1] == "0" {
		result += " "
	} else {
		result += digitos[0:1]
	}
	if digitos[0:1] == "0" {
		result += " "
	} else {
		result += ","
	}
	if digitos[0:2] == "00" {
		result += " "
	} else {
		result += digitos[1:2]
	}
	if digitos[0:3] == "000" {
		result += " "
	} else {
		result += digitos[2:3]
	}
	result += digitos[3:4]
	result += "."
	result += digitos[5:6]
	result += digitos[6:7]
	return result
}

func mainPara() {
	wsT = fitPic(roundDiv(decQuo(big.NewInt(wsAmt), big.NewInt(3), 38), pow10(38)), 9, false)
	wsT = fitPic(roundDiv(decQuo(big.NewInt(wsAmt), big.NewInt(7), 38), pow10(38)), 9, false)
	wsEd = editarWsEd(wsAmt)
	roundDivValue = fitInt(roundDivValue+fmtPicValue+fitPicValue+bigValue+formatScaledValue+scaleFloatValue+decAddValue+pow10Value+strconvValue+stringsValue+self+locale+decimal+roundHalfEven, 4, false)
	log.Printf("%s %s %s", wsEd, fmtPic(big.NewInt(wsT), 7, 2, false), fmtPic(big.NewInt(int64(roundDivValue)), 4, 0, false))
	roundDivP()
	fmtPicP()
}

func roundDivP() {
	log.Println("P1")
}

func fmtPicP() {
	log.Println("P2")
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
