package main

import (
	"fmt"
	"log"
	"math/big"
	"strconv"
	"strings"
)

var cuenta *Cuenta
var ahorro *CuentaAhorro
var primero *Nodo
var actual *Nodo
var nuevo *Nodo
var suma int
var i int

type CuentaVirtual interface {
	destroy()
}

type Cuenta struct {
	vtCuenta    CuentaVirtual
	titular     string
	saldo       int64
	movimientos int
	tasa        float64
}

type CuentaAhorroVirtual interface {
	destroy()
}

type CuentaAhorro struct {
	Cuenta
	vtCuentaAhorro CuentaAhorroVirtual
	meta           int64
}

type Nodo struct {
	valor     int
	siguiente *Nodo
}

func (self *Cuenta) registrar(detalle string) {
	self.movimientos++
	log.Printf("  [%v] %s", self.movimientos, detalle)
}

func (self *Cuenta) setTasa(valor float64) {
	if valor < 0 {
		self.tasa = 0
	} else if valor > 10 {
		self.tasa = 10
	} else {
		self.tasa = valor
	}
}

func (self *Cuenta) getEstado() string {
	var result string
	if big.NewInt(self.saldo).Cmp(big.NewInt(1000_0000)) > 0 {
		result = "holgada"
	} else if big.NewInt(self.saldo).Cmp(big.NewInt(0)) > 0 {
		result = "ajustada"
	} else {
		result = "sin fondos"
	}
	return result
}

func (self *Cuenta) create(aTitular string, aSaldo int64) {
	self.titular = aTitular
	self.saldo = aSaldo
	self.movimientos = 0
	self.tasa = 0.5
	log.Printf("Cuenta abierta: %s", self.titular)
}

func (self *Cuenta) destroy() {
	log.Printf("Cuenta cerrada: %s", self.titular)
}

func (self *Cuenta) depositar(monto int64) {
	self.saldo = narrow(decAdd(big.NewInt(self.saldo), big.NewInt(monto)))
	self.registrar(fmt.Sprintf("deposito %s", formatScaled(roundDiv(big.NewInt(monto), big.NewInt(100)), 2)))
}

func (self *Cuenta) retirar(monto int64) bool {
	var result bool
	if big.NewInt(monto).Cmp(big.NewInt(self.saldo)) > 0 {
		self.registrar(fmt.Sprintf("retiro rechazado %s", formatScaled(roundDiv(big.NewInt(monto), big.NewInt(100)), 2)))
		result = false
		return result
	}
	self.saldo = narrow(decSub(big.NewInt(self.saldo), big.NewInt(monto)))
	self.registrar(fmt.Sprintf("retiro %s", formatScaled(roundDiv(big.NewInt(monto), big.NewInt(100)), 2)))
	result = true
	return result
}

func (self *Cuenta) resumen() string {
	return fmt.Sprintf("%s saldo=%s tasa=%s", self.titular, formatScaled(roundDiv(big.NewInt(self.saldo), big.NewInt(100)), 2), strconv.FormatFloat(self.tasa, 'g', 15, 64))
}

func (self *CuentaAhorro) create(aTitular string, aSaldo int64, aMeta int64) {
	self.Cuenta.create(aTitular, aSaldo)
	self.meta = aMeta
	self.setTasa(2.25)
}

func (self *CuentaAhorro) resumen2() string {
	return fmt.Sprintf("%s meta=%s", self.Cuenta.resumen(), formatScaled(roundDiv(big.NewInt(self.meta), big.NewInt(100)), 2))
}

func (self *CuentaAhorro) faltante() int64 {
	var result int64
	if big.NewInt(self.saldo).Cmp(big.NewInt(self.meta)) >= 0 {
		result = 0
	} else {
		result = narrow(decSub(big.NewInt(self.meta), big.NewInt(self.saldo)))
	}
	return result
}

func (self *Nodo) create(aValor int) {
	self.valor = aValor
	self.siguiente = nil
}

func main() {
	log.SetFlags(0)
	cuenta = newCuentaCreate("Ana Ruiz", 1000_5000)
	cuenta.depositar(250_2500)
	if cuenta.retirar(5000_0000) {
		log.Println("Retiro aprobado")
	} else {
		log.Println("Retiro denegado")
	}
	cuenta.retirar(100_1000)
	cuenta.titular = "Ana M. Ruiz"
	cuenta.setTasa(99)
	log.Printf("%s", cuenta.resumen())
	log.Printf("Movimientos: %v", cuenta.movimientos)
	log.Printf("Estado: %s", cuenta.getEstado())
	ahorro = newCuentaAhorroCreate("Luis Mora", 300_0000, 800_7500)
	ahorro.depositar(99_9900)
	log.Printf("%s", ahorro.resumen2())
	log.Printf("Faltante: %s", formatScaled(roundDiv(big.NewInt(ahorro.faltante()), big.NewInt(100)), 2))
	ahorro.meta = 350_0000
	log.Printf("Faltante: %s", formatScaled(roundDiv(big.NewInt(ahorro.faltante()), big.NewInt(100)), 2))
	ahorro.depositar(20_0000)
	log.Printf("Estado: %s / faltante %s", ahorro.getEstado(), formatScaled(roundDiv(big.NewInt(ahorro.faltante()), big.NewInt(100)), 2))
	cuenta = ahorro.asCuenta()
	log.Printf("Alias: %s", cuenta.titular)
	primero = newNodoCreate(10)
	actual = primero
	for i = 2; i <= 4; i++ {
		nuevo = newNodoCreate(i * 10)
		actual.siguiente = nuevo
		actual = nuevo
	}
	suma = 0
	actual = primero
	for actual != nil {
		suma += actual.valor
		actual = actual.siguiente
	}
	log.Printf("Suma de la lista: %v", suma)
	if primero.siguiente.siguiente.siguiente.siguiente == nil {
		log.Println("Fin de la lista")
	}
	if ahorro != nil {
		ahorro.vtCuentaAhorro.destroy()
	}
}

func newCuentaCreate(aTitular string, aSaldo int64) *Cuenta {
	created := &Cuenta{}
	created.vtCuenta = created
	created.create(aTitular, aSaldo)
	return created
}

func newCuentaAhorroCreate(aTitular string, aSaldo int64, aMeta int64) *CuentaAhorro {
	created := &CuentaAhorro{}
	created.vtCuenta = created
	created.vtCuentaAhorro = created
	created.create(aTitular, aSaldo, aMeta)
	return created
}

func newNodoCreate(aValor int) *Nodo {
	created := &Nodo{}
	created.create(aValor)
	return created
}

func (self *CuentaAhorro) asCuenta() *Cuenta {
	if self == nil {
		return nil
	}
	return &self.Cuenta
}

func decAdd(left, right *big.Int) *big.Int {
	return new(big.Int).Add(left, right)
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
