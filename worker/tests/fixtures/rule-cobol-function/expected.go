package main

import (
	"fmt"
	"log"
	"math/big"
	"strings"
	"time"
)

var wsNombre = "  ana ruiz  "
var wsTexto = "            "
var wsA = -17
var wsResto int
var wsFecha = "        "

func main() {
	log.SetFlags(0)
	wsTexto = fmt.Sprintf("%-12.12s", strings.ToUpper(strings.TrimSpace(wsNombre)))
	wsResto = fitInt((wsA%5+5)%5, 4, true)
	wsFecha = fmt.Sprintf("%-8.8s", currentDate()[0:8])
	log.Printf("%s %s", wsTexto, fmtPic(big.NewInt(int64(wsResto)), 4, 0, true))
}

func currentDate() string {
	now := time.Now()
	hundredths := fmt.Sprintf("%02d", now.Nanosecond()/10000000)
	return now.Format("20060102150405") + hundredths + now.Format("-0700")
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
