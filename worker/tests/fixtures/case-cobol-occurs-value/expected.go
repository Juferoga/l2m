package main

import (
	"log"
	"math/big"
	"strings"
)

var wsI = 0
var wsPendientes = 0
var wsEstado = func() (items [7]string) { for i := range items { items[i] = "P" }; return }()
var wsCodigo = func() (items [7]string) { for i := range items { items[i] = "AB  " }; return }()
var wsCant = func() (items [7]int) { for i := range items { items[i] = 5 }; return }()
var wsPrecio = func() (items [7]int64) { for i := range items { items[i] = -1_25 }; return }()
var wsNota [7]int
var wsDigito = func() (items [5]int) { for i := range items { items[i] = 3 }; return }()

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
