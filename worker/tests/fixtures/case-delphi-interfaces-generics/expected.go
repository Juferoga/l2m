package main

import (
	"fmt"
	"log"
	"strconv"
)

var tarifa *ITarifa
var montos *ParInteger
var nombres *ParString
var caja *CajaDouble

type ITarifaVirtual interface {
	calcular(int) int
	nombre() string
}

type ITarifa struct {
	vtITarifa ITarifaVirtual
}

type TarifaFijaVirtual interface {
	calcular(int) int
	nombre() string
}

type TarifaFija struct {
	ITarifa
	vtTarifaFija TarifaFijaVirtual
	valor        int
}

type TarifaPorcentualVirtual interface {
	calcular(int) int
	nombre() string
}

type TarifaPorcentual struct {
	ITarifa
	vtTarifaPorcentual TarifaPorcentualVirtual
	porcentaje         int
}

type ParInteger struct {
	primero int
	segundo int
}

type ParString struct {
	primero string
	segundo string
}

type CajaDouble struct {
	valor float64
	usos  int
}

func (self *ITarifa) calcular(monto int) int {
	panic("método abstracto invocado")
}

func (self *ITarifa) nombre() string {
	panic("método abstracto invocado")
}

func (self *TarifaFija) nombre() string {
	return "fija"
}

func (self *TarifaFija) create(aValor int) {
	self.valor = aValor
}

func (self *TarifaFija) calcular(monto int) int {
	return monto + self.valor
}

func (self *TarifaPorcentual) create(aPorcentaje int) {
	self.porcentaje = aPorcentaje
}

func (self *TarifaPorcentual) calcular(monto int) int {
	return monto + monto*self.porcentaje/100
}

func (self *TarifaPorcentual) nombre() string {
	return fmt.Sprintf("porcentual %v%%", self.porcentaje)
}

func (self *ParInteger) create(aPrimero int, aSegundo int) {
	self.primero = aPrimero
	self.segundo = aSegundo
}

func (self *ParInteger) primero2() int {
	return self.primero
}

func (self *ParInteger) segundo2() int {
	return self.segundo
}

func (self *ParInteger) intercambiar() {
	var temporal int
	temporal = self.primero
	self.primero = self.segundo
	self.segundo = temporal
}

func (self *ParString) create(aPrimero string, aSegundo string) {
	self.primero = aPrimero
	self.segundo = aSegundo
}

func (self *ParString) primero2() string {
	return self.primero
}

func (self *ParString) segundo2() string {
	return self.segundo
}

func (self *ParString) intercambiar() {
	var temporal string
	temporal = self.primero
	self.primero = self.segundo
	self.segundo = temporal
}

func (self *CajaDouble) guardar(aValor float64) {
	self.valor = aValor
	self.usos++
}

func (self *CajaDouble) sacar() float64 {
	return self.valor
}

func aplicar(tarifa2 *ITarifa, monto int) string {
	return fmt.Sprintf("%s: %v", tarifa2.vtITarifa.nombre(), tarifa2.vtITarifa.calcular(monto))
}

func main() {
	log.SetFlags(0)
	tarifa = newTarifaFijaCreate(1500).asITarifa()
	log.Printf("%s", aplicar(tarifa, 20000))
	tarifa = newTarifaPorcentualCreate(19).asITarifa()
	log.Printf("%s", aplicar(tarifa, 20000))
	log.Printf("%s", tarifa.vtITarifa.nombre())
	montos = newParIntegerCreate(120, 45)
	log.Printf("Par: %v y %v", montos.primero2(), montos.segundo2())
	montos.intercambiar()
	log.Printf("Intercambiado: %v y %v", montos.primero2(), montos.segundo2())
	log.Printf("Suma: %v", montos.primero2()+montos.segundo2())
	nombres = newParStringCreate("ana", "luis")
	nombres.intercambiar()
	log.Printf("%s antes que %s", nombres.primero2(), nombres.segundo2())
	caja = newCajaDouble()
	caja.guardar(12.5)
	caja.guardar(caja.sacar() * 2)
	log.Printf("Caja: %s en %v usos", strconv.FormatFloat(caja.sacar(), 'g', 15, 64), caja.usos)
}

func newTarifaFijaCreate(aValor int) *TarifaFija {
	created := &TarifaFija{}
	created.vtITarifa = created
	created.vtTarifaFija = created
	created.create(aValor)
	return created
}

func newTarifaPorcentualCreate(aPorcentaje int) *TarifaPorcentual {
	created := &TarifaPorcentual{}
	created.vtITarifa = created
	created.vtTarifaPorcentual = created
	created.create(aPorcentaje)
	return created
}

func newParIntegerCreate(aPrimero int, aSegundo int) *ParInteger {
	created := &ParInteger{}
	created.create(aPrimero, aSegundo)
	return created
}

func newParStringCreate(aPrimero string, aSegundo string) *ParString {
	created := &ParString{}
	created.create(aPrimero, aSegundo)
	return created
}

func newCajaDouble() *CajaDouble {
	created := &CajaDouble{}
	return created
}

func (self *TarifaFija) asITarifa() *ITarifa {
	if self == nil {
		return nil
	}
	return &self.ITarifa
}

func (self *TarifaPorcentual) asITarifa() *ITarifa {
	if self == nil {
		return nil
	}
	return &self.ITarifa
}
