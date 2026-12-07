package main

import (
	"log"
	"math/big"
	"strings"
)

var wsI = 0
var wsPendientes = 0
var wsEstado [7]string
var wsCodigo [7]string
var wsCant [7]int
var wsPrecio [7]int64
var wsNota [7]int
var wsDigito [5]int

func init() {
	for i := range wsEstado {
		wsEstado[i] = "P"
	}
	for i := range wsCodigo {
		wsCodigo[i] = "AB  "
	}
	for i := range wsCant {
		wsCant[i] = 5
	}
	for i := range wsPrecio {
		wsPrecio[i] = -1_25
	}
	for i := range wsDigito {
		wsDigito[i] = 3
	}
}

func main() {
	log.SetFlags(0)
	for wsI = 1; wsI <= 7; wsI++ {
		if wsEstado[wsI-1] == "P" {
			wsPendientes = fitInt(wsPendientes+1, 1, false)
		}
	}
	log.Printf("%s %s%s", fmtPic(big.NewInt(int64(wsPendientes)), 1, 0, false), wsCodigo[0], fmtPic(big.NewInt(int64(wsCant[1])), 3, 0, false))
	log.Printf("%s %s %s", fmtPic(big.NewInt(wsPrecio[2]), 3, 2, true), fmtPic(big.NewInt(int64(wsNota[3])), 2, 0, false), fmtPic(big.NewInt(int64(wsDigito[4])), 1, 0, false))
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
