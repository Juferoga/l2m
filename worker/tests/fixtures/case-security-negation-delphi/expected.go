package main

import "log"

var a int
var b int
var x float64
var y float64

func main() {
	log.SetFlags(0)
	b = 10
	y = 3.0
	a = -(-b)
	x = -(-y)
	a -= -b
	log.Printf("%v %v", a, b)
	if x == y {
		log.Println("X OK")
	}
}
