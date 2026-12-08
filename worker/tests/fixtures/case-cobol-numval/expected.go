package main

import (
	"log"
	"math/big"
	"strings"
)

var wsPrecioTxt = "  1234.56CR "
var wsPrecio int64 = 0
var wsRedondo int64 = 0
var wsCantidad = 0
var wsRechazos = 0

func main() {
	log.SetFlags(0)
	if testNumval(wsPrecioTxt) != 0 {
		wsRechazos = fitInt(wsRechazos+1, 4, false)
	} else {
		wsPrecio = fitPic(numval(wsPrecioTxt, 2), 9, true)
		wsRedondo = fitPic(roundDiv(decMul(numval(wsPrecioTxt, 18), big.NewInt(2)), big.NewInt(100000000000000000)), 8, true)
		wsCantidad = fitInt(int(narrow(numval(" 42 ", 0))), 4, false)
	}
	log.Printf("%s %s %s", fmtPic(big.NewInt(wsPrecio), 7, 2, true), fmtPic(big.NewInt(wsRedondo), 7, 1, true), fmtPic(big.NewInt(int64(wsCantidad)), 4, 0, false))
	log.Printf("RECHAZOS %s", fmtPic(big.NewInt(int64(wsRechazos)), 4, 0, false))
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

func numval(text string, scale int) *big.Int {
	text = strings.TrimRight(text, " \x00")
	digits := ""
	decimals := 0
	point := false
	sign := 0
	for i := 0; i < len(text); i++ {
		ch := text[i]
		if i+1 < len(text) {
			pair := strings.ToUpper(text[i : i+2])
			if pair == "CR" || pair == "DB" {
				sign = -1
				break
			}
		}
		switch {
		case ch >= '0' && ch <= '9':
			if ch == '0' && digits == "" && !point {
				continue
			}
			digits += string(ch)
			if point {
				decimals++
			}
		case ch == '+' || ch == '-':
			if sign == 0 {
				sign = 1
				if ch == '-' {
					sign = -1
				}
			}
		case ch == '.':
			point = true
		}
	}
	if decimals > scale {
		digits = digits[:len(digits)-(decimals-scale)]
	} else {
		digits += strings.Repeat("0", scale-decimals)
	}
	value, ok := new(big.Int).SetString(digits, 10)
	if !ok {
		return new(big.Int)
	}
	if sign < 0 {
		value.Neg(value)
	}
	return value
}

func testNumval(text string) int {
	size := len(text)
	digit := func(ch byte) bool { return ch >= '0' && ch <= '9' }
	if size == 0 {
		return 1
	}
	n := 0
	sign := false
leading:
	for ; n < size; n++ {
		switch ch := text[n]; {
		case digit(ch) || ch == '.':
			break leading
		case ch == '+' || ch == '-':
			if sign {
				return n + 1
			}
			sign = true
		case ch != ' ':
			return n + 1
		}
	}
	if n == size {
		return size + 1
	}
	digits := 0
	point := false
	space := false
body:
	for ; n < size; n++ {
		ch := text[n]
		switch {
		case digit(ch):
			digits++
			if digits > 38 || space {
				return n + 1
			}
		case ch == '.':
			if point || space {
				return n + 1
			}
			point = true
			if digits > 0 && !digit(text[n-1]) {
				return n + 1
			}
			if digits == 0 && n < size-1 && !digit(text[n+1]) {
				return n + 2
			}
		case ch == ' ':
			space = true
		case ch == '+' || ch == '-':
			if sign {
				return n + 1
			}
			n++
			break body
		case ch == 'C' || ch == 'D':
			if sign {
				return n + 1
			}
			next := byte('R')
			if ch == 'D' {
				next = 'B'
			}
			if n < size-1 && text[n+1] == next {
				n += 2
				break body
			}
			return n + 2
		default:
			return n + 1
		}
	}
	if digits == 0 {
		return size + 1
	}
	for ; n < size; n++ {
		if text[n] != ' ' {
			return n + 1
		}
	}
	return 0
}
