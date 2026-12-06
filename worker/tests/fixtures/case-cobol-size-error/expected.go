package main

import (
	"log"
	"math/big"
	"strings"
)

var a = 999
var b = 0
var c int64 = 0
var d int64 = 0
var n = 12345

func main() {
	log.SetFlags(0)
	a = fitInt(a+1, 3, false)
	log.Printf("A %s", fmtPic(big.NewInt(int64(a)), 3, 0, false))
	a = fitInt(1005, 3, false)
	log.Printf("A %s", fmtPic(big.NewInt(int64(a)), 3, 0, false))
	a = fitInt(-7, 3, false)
	log.Printf("A %s", fmtPic(big.NewInt(int64(a)), 3, 0, false))
	b = fitInt(-1234, 3, true)
	log.Printf("B %s", fmtPic(big.NewInt(int64(b)), 3, 0, true))
	c = fitPic(big.NewInt(12345_67), 5, false)
	log.Printf("C %s", fmtPic(big.NewInt(c), 3, 2, false))
	c = fitPic(big.NewInt(12345_68), 5, false)
	log.Printf("C %s", fmtPic(big.NewInt(c), 3, 2, false))
	d = fitPic(roundDiv(decSub(big.NewInt(0), big.NewInt(99999_995)), big.NewInt(10)), 5, true)
	log.Printf("D %s", fmtPic(big.NewInt(d), 3, 2, true))
	a = fitInt(n, 3, false)
	log.Printf("A %s", fmtPic(big.NewInt(int64(a)), 3, 0, false))
	a = fitInt(-5, 3, false)
	log.Printf("A %s", fmtPic(big.NewInt(int64(a)), 3, 0, false))
	a = 7
	if 1000+a < 1000 && 1000+a > -1000 {
		a = fitInt(1000+a, 3, false)
		log.Printf("OK %s", fmtPic(big.NewInt(int64(a)), 3, 0, false))
	} else {
		log.Printf("SIZE ERROR %s", fmtPic(big.NewInt(int64(a)), 3, 0, false))
	}
	if 1+a < 1000 && 1+a > -1000 {
		a = fitInt(1+a, 3, false)
		log.Printf("OK %s", fmtPic(big.NewInt(int64(a)), 3, 0, false))
	} else {
		log.Printf("SIZE ERROR %s", fmtPic(big.NewInt(int64(a)), 3, 0, false))
	}
	if a+995 < 1000 && a+995 > -1000 {
		a = fitInt(a+995, 3, false)
	} else {
		log.Printf("SIZE ERROR %s", fmtPic(big.NewInt(int64(a)), 3, 0, false))
	}
	if big.NewInt(999_995).Cmp(big.NewInt(999_995)) < 0 && big.NewInt(999_995).Cmp(big.NewInt(-999_995)) > 0 {
		c = fitPic(big.NewInt(1000_00), 5, false)
	} else {
		log.Printf("SIZE ERROR C %s", fmtPic(big.NewInt(c), 3, 2, false))
	}
	if big.NewInt(999_995).Cmp(big.NewInt(1000_000)) < 0 && big.NewInt(999_995).Cmp(big.NewInt(-1000_000)) > 0 {
		c = fitPic(big.NewInt(999_99), 5, false)
		log.Printf("OK C %s", fmtPic(big.NewInt(c), 3, 2, false))
	} else {
		log.Printf("SIZE ERROR C %s", fmtPic(big.NewInt(c), 3, 2, false))
	}
	if -5 < 1000 && -5 > -1000 {
		a = fitInt(-5, 3, false)
		log.Printf("OK NEG %s", fmtPic(big.NewInt(int64(a)), 3, 0, false))
	} else {
		log.Printf("SIZE ERROR NEG %s", fmtPic(big.NewInt(int64(a)), 3, 0, false))
	}
	log.Printf("DIV0 %s", fmtPic(big.NewInt(int64(a)), 3, 0, false))
}

func decSub(left, right *big.Int) *big.Int {
	return new(big.Int).Sub(left, right)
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
