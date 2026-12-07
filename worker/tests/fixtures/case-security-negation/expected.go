package main

import (
	"log"
	"math/big"
	"strings"
)

var wsA = 0
var wsB = 10
var wsC float64
var wsD float64 = 3

func mainPara() {
	wsA = -(-wsB)
	wsA = -(-wsB)
	wsC = -(-wsD)
	log.Printf("%s %s", fmtPic(big.NewInt(int64(wsA)), 4, 0, true), fmtPic(big.NewInt(int64(wsB)), 4, 0, true))
	if wsC == wsD {
		log.Println("C OK")
	}
}

func main() {
	log.SetFlags(0)
	mainPara()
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
