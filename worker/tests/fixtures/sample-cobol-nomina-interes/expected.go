package main

import (
	"log"
	"math/big"
	"strings"
)

var wsEmployeeName = "ANA PRUEBA                    "
var wsBaseSalary int64 = 2500000_00
var wsOvertimeHours = 12
var wsHourRate int64 = 15625_50
var wsGrossPay int64 = 0
var wsDeduction int64 = 0
var wsNetPay int64 = 0
var wsCategory = 2
var wsPrincipal int64 = 1000000_00
var wsRate int64 = 125
var wsMonth = 0
var wsInterest int64 = 0

func mainProc() {
	payroll()
	interest()
	log.Println("PROCESO TERMINADO")
}

func payroll() {
	wsGrossPay = narrow(decAdd(big.NewInt(wsBaseSalary), decMul(big.NewInt(int64(wsOvertimeHours)), big.NewInt(wsHourRate))))
	switch {
	case wsCategory == 1:
		wsDeduction = 50000_00
	case wsCategory >= 2 && wsCategory <= 3:
		wsDeduction = 120000_00
	default:
		wsDeduction = 0
	}
	wsNetPay = fitPic(decSub(big.NewInt(wsGrossPay), big.NewInt(wsDeduction)), 11, false)
	if wsCategory == 2 || wsCategory == 3 {
		log.Printf("EMPLEADO SENIOR: %s", wsEmployeeName)
	}
	log.Printf("NETO A PAGAR: %s", fmtPic(big.NewInt(wsNetPay), 9, 2, false))
}

func interest() {
	for wsMonth = 1; wsMonth <= 12; wsMonth++ {
		wsInterest = fitPic(roundDiv(decMul(big.NewInt(wsPrincipal), big.NewInt(wsRate)), big.NewInt(10000)), 9, false)
		wsPrincipal = fitPic(decAdd(big.NewInt(wsPrincipal), big.NewInt(wsInterest)), 11, false)
	}
	log.Printf("SALDO FINAL: %s", fmtPic(big.NewInt(wsPrincipal), 9, 2, false))
}

func main() {
	log.SetFlags(0)
	mainProc()
}

func decAdd(left, right *big.Int) *big.Int {
	return new(big.Int).Add(left, right)
}

func decSub(left, right *big.Int) *big.Int {
	return new(big.Int).Sub(left, right)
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
