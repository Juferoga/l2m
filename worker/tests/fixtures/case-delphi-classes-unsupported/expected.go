package main

import "log"

var c *Contador

type IFiguraVirtual interface {
	area() int
}

type IFigura struct {
	vtIFigura IFiguraVirtual
}

type Contador struct {
	valor int
}

func (self *IFigura) area() int {
	panic("método abstracto invocado")
}

func (self *Contador) create(inicial int) {
	self.valor = inicial
}

func (self *Contador) sumar(n int) {
	self.valor += n
}

func (self *Contador) sumar2(n int, m int) {
	self.valor = self.valor + n + m
}

func contadorNuevo() *Contador {
	return newContadorCreate(0)
}

func (self *Contador) valor2() int {
	return self.valor
}

func main() {
	log.SetFlags(0)
	c = newContadorCreate(10)
	c.sumar(5)
	log.Printf("%v", c.valor2())
}

func newContadorCreate(inicial int) *Contador {
	created := &Contador{}
	created.create(inicial)
	return created
}
