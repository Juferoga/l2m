package main

import (
	"log"
	"math/big"
	"strings"
)

const MAX_ITEMS = 5
const TAX_RATE = 0.19

var prices [5]int64
var stock [5]int
var i int
var total int
var amount int64
var level string

func itemValue(price int64, qty int) int64 {
	return narrow(decMul(big.NewInt(price), big.NewInt(int64(qty))))
}

func classify(units int) string {
	var result string
	switch {
	case units == 0:
		result = "AGOTADO"
	case units >= 1 && units <= 10:
		result = "BAJO"
	case units == 11 || units == 12 || units == 13 || units == 14 || units == 15:
		result = "MEDIO"
	default:
		result = "ALTO"
	}
	return result
}

func report(name string, value int64) {
	log.Printf("%s: %s", name, formatScaled(roundDiv(big.NewInt(value), big.NewInt(100)), 2))
}

func main() {
	log.SetFlags(0)
	for i = 1; i <= MAX_ITEMS; i++ {
		prices[i-1] = narrow(decMul(decMul(big.NewInt(1250_50), big.NewInt(int64(i))), big.NewInt(100)))
		stock[i-1] = i * 4
	}
	total = 0
	amount = 0
	i = 1
	for i <= MAX_ITEMS {
		amount = narrow(decAdd(big.NewInt(amount), big.NewInt(itemValue(prices[i-1], stock[i-1]))))
		total += stock[i-1]
		i++
	}
	for {
		i--
		if i <= 1 {
			break
		}
	}
	level = classify(total)
	log.Printf("Unidades: %d (%s)", total, level)
	report("Valor inventario", amount)
	if big.NewInt(amount).Cmp(big.NewInt(50000_0000)) > 0 {
		log.Printf("Inventario alto con impuesto: %s", formatScaled(roundDiv(decMul(big.NewInt(amount), decAdd(big.NewInt(1_00), big.NewInt(19))), big.NewInt(10000)), 2))
	} else {
		log.Println("Inventario normal")
	}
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

func roundDiv(value, divisor *big.Int) *big.Int {
	half := new(big.Int).Quo(divisor, big.NewInt(2))
	if value.Sign() < 0 {
		half.Neg(half)
	}
	return decDiv(new(big.Int).Add(value, half), divisor)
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
