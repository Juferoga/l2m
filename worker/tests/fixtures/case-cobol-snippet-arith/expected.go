package main

import (
	"log"
	"math/big"
	"strings"
)

var wsTotalAmount int64
var wsPrice int
var wsQty int

func main() {
	log.SetFlags(0)
	wsTotalAmount = narrow(decMul(decMul(big.NewInt(int64(wsPrice)), big.NewInt(int64(wsQty))), big.NewInt(100)))
	if big.NewInt(wsTotalAmount).Cmp(big.NewInt(1000_50)) > 0 {
		log.Println("DESCUENTO")
		wsTotalAmount = narrow(decSub(big.NewInt(wsTotalAmount), big.NewInt(50_00)))
	}
	log.Printf("TOTAL: %s", formatScaled(big.NewInt(wsTotalAmount), 2))
}

func decSub(left, right *big.Int) *big.Int {
	return new(big.Int).Sub(left, right)
}

func decMul(left, right *big.Int) *big.Int {
	return new(big.Int).Mul(left, right)
}

func narrow(value *big.Int) int64 {
	if !value.IsInt64() {
		panic("desbordamiento decimal: el valor no cabe en int64")
	}
	return value.Int64()
}

func formatScaled(value *big.Int, scale int) string {
	sign := ""
	if value.Sign() < 0 {
		sign = "-"
	}
	text := new(big.Int).Abs(value).String()
	if len(text) < scale+1 {
		text = strings.Repeat("0", scale+1-len(text)) + text
	}
	if scale == 0 {
		return sign + text
	}
	return sign + text[:len(text)-scale] + "." + text[len(text)-scale:]
}
