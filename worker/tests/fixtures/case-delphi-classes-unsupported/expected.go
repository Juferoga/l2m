package main

import "log"

// TODO(legacy2modern): DELPHI-CLASS IFigura = interface function Area : Integer; end;
// TODO(legacy2modern): DELPHI-UNKNOWN procedure TContador.Sumar(N : Integer);
// TODO(legacy2modern): DELPHI-UNKNOWN procedure TContador.Sumar(N, M : Integer);
// TODO(legacy2modern): DELPHI-CLASS class function TContador.Nuevo : TContador;

var c *Contador

type Contador struct {
	valor int
}

func (self *Contador) create(inicial int) {
	self.valor = inicial
}

func (self *Contador) valor2() int {
	return self.valor
}

func main() {
	log.SetFlags(0)
	c = newContadorCreate(10)
	// TODO(legacy2modern): DELPHI-UNKNOWN C.Sumar(5)
	log.Printf("%v", c.valor2())
}

func newContadorCreate(inicial int) *Contador {
	created := &Contador{}
	created.create(inicial)
	return created
}
