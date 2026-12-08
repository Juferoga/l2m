package main

import (
	"fmt"
	"log"
)

const PI3 = 3.14

var figuras [4]*Figura
var operaciones [2]*Operacion
var total float64
var i int

type FiguraVirtual interface {
	destroy()
	area() float64
	perimetro() float64
	describir() string
	escalar(int)
}

type Figura struct {
	vtFigura FiguraVirtual
	nombre   string
	escala   int
}

type RectanguloVirtual interface {
	destroy()
	area() float64
	perimetro() float64
	describir() string
	escalar(int)
}

type Rectangulo struct {
	Figura
	vtRectangulo RectanguloVirtual
	ancho        float64
	alto         float64
}

type CuadradoVirtual interface {
	destroy()
	area() float64
	perimetro() float64
	describir() string
	escalar(int)
}

type Cuadrado struct {
	Rectangulo
	vtCuadrado CuadradoVirtual
}

type CirculoVirtual interface {
	destroy()
	area() float64
	perimetro() float64
	describir() string
	escalar(int)
}

type Circulo struct {
	Figura
	vtCirculo CirculoVirtual
	radio     int
}

type OperacionVirtual interface {
	aplicar(int, int) int
	nombre() string
}

type Operacion struct {
	vtOperacion OperacionVirtual
}

type SumaVirtual interface {
	aplicar(int, int) int
	nombre() string
}

type Suma struct {
	Operacion
	vtSuma SumaVirtual
}

type RestaVirtual interface {
	aplicar(int, int) int
	nombre() string
}

type Resta struct {
	Operacion
	vtResta RestaVirtual
}

func (self *Figura) create(aNombre string) {
	self.nombre = aNombre
	self.escala = 1
}

func (self *Figura) destroy() {
	log.Printf("Destruyendo %s", self.nombre)
}

func (self *Figura) area() float64 {
	return 0
}

func (self *Figura) perimetro() float64 {
	return 0
}

func (self *Figura) describir() string {
	return fmt.Sprintf("%s area=%.2f perimetro=%.2f", self.nombre, self.vtFigura.area(), self.vtFigura.perimetro())
}

func (self *Figura) escalar(factor int) {
	self.escala = self.escala * factor
}

func (self *Figura) linea() string {
	return fmt.Sprintf("* %s (x%v)", self.vtFigura.describir(), self.escala)
}

func (self *Rectangulo) create(aAncho float64, aAlto float64) {
	self.Figura.create("Rectangulo")
	self.ancho = aAncho
	self.alto = aAlto
}

func (self *Rectangulo) area() float64 {
	return self.ancho * self.alto
}

func (self *Rectangulo) perimetro() float64 {
	return 2 * (self.ancho + self.alto)
}

func (self *Rectangulo) escalar(factor int) {
	self.Figura.escalar(factor)
	self.ancho = self.ancho * float64(factor)
	self.alto = self.alto * float64(factor)
}

func (self *Cuadrado) create(aLado float64) {
	self.Rectangulo.create(aLado, aLado)
	self.nombre = "Cuadrado"
}

func (self *Cuadrado) describir() string {
	return "Cuadrado especial: " + self.Figura.describir()
}

func (self *Circulo) create(aRadio int) {
	self.Figura.create("Circulo")
	self.radio = aRadio
}

func (self *Circulo) area() float64 {
	return PI3 * float64(self.radio) * float64(self.radio)
}

func (self *Circulo) perimetro() float64 {
	return 2 * PI3 * float64(self.radio)
}

func (self *Circulo) describir() string {
	return fmt.Sprintf("Circulo r=%v %s", self.radio, self.Figura.describir())
}

func (self *Circulo) escalar(factor int) {
	self.Figura.escalar(factor)
	self.radio = self.radio * factor
}

func (self *Operacion) aplicar(a int, b int) int {
	panic("método abstracto invocado")
}

func (self *Operacion) nombre() string {
	panic("método abstracto invocado")
}

func (self *Operacion) informe(a int, b int) string {
	return fmt.Sprintf("%s(%v, %v) = %v", self.vtOperacion.nombre(), a, b, self.vtOperacion.aplicar(a, b))
}

func (self *Suma) aplicar(a int, b int) int {
	return a + b
}

func (self *Suma) nombre() string {
	return "suma"
}

func (self *Resta) aplicar(a int, b int) int {
	return a - b
}

func (self *Resta) nombre() string {
	return "resta"
}

func mostrar(f *Figura) {
	log.Printf("%s", f.linea())
}

func main() {
	log.SetFlags(0)
	figuras[0] = newRectanguloCreate(3, 4.5).asFigura()
	figuras[1] = newCuadradoCreate(2).asFigura()
	figuras[2] = newCirculoCreate(5).asFigura()
	figuras[3] = newFiguraCreate("Generica")
	total = 0
	for i = 1; i <= 3; i++ {
		mostrar(figuras[i-1])
		total = total + figuras[i-1].vtFigura.area()
	}
	log.Printf("Area total: %.2f", total)
	for i = 1; i <= 3; i++ {
		figuras[i-1].vtFigura.escalar(2)
	}
	log.Println("Despues de escalar")
	for i = 1; i <= 4; i++ {
		log.Printf("%s", figuras[i-1].vtFigura.describir())
	}
	log.Printf("Escala del circulo: %v", figuras[3-1].escala)
	for i = 1; i <= 4; i++ {
		if figuras[i-1] != nil {
			figuras[i-1].vtFigura.destroy()
		}
	}
	operaciones[0] = newSuma().asOperacion()
	operaciones[1] = newResta().asOperacion()
	for i = 1; i <= 2; i++ {
		log.Printf("%s", operaciones[i-1].informe(10, 4))
	}
}

func newFiguraCreate(aNombre string) *Figura {
	created := &Figura{}
	created.vtFigura = created
	created.create(aNombre)
	return created
}

func newRectanguloCreate(aAncho float64, aAlto float64) *Rectangulo {
	created := &Rectangulo{}
	created.vtFigura = created
	created.vtRectangulo = created
	created.create(aAncho, aAlto)
	return created
}

func newCuadradoCreate(aLado float64) *Cuadrado {
	created := &Cuadrado{}
	created.vtFigura = created
	created.vtRectangulo = created
	created.vtCuadrado = created
	created.create(aLado)
	return created
}

func newCirculoCreate(aRadio int) *Circulo {
	created := &Circulo{}
	created.vtFigura = created
	created.vtCirculo = created
	created.create(aRadio)
	return created
}

func newSuma() *Suma {
	created := &Suma{}
	created.vtOperacion = created
	created.vtSuma = created
	return created
}

func newResta() *Resta {
	created := &Resta{}
	created.vtOperacion = created
	created.vtResta = created
	return created
}

func (self *Rectangulo) asFigura() *Figura {
	if self == nil {
		return nil
	}
	return &self.Figura
}

func (self *Cuadrado) asFigura() *Figura {
	if self == nil {
		return nil
	}
	return &self.Figura
}

func (self *Circulo) asFigura() *Figura {
	if self == nil {
		return nil
	}
	return &self.Figura
}

func (self *Suma) asOperacion() *Operacion {
	if self == nil {
		return nil
	}
	return &self.Operacion
}

func (self *Resta) asOperacion() *Operacion {
	if self == nil {
		return nil
	}
	return &self.Operacion
}
