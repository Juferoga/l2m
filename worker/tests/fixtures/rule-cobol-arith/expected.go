package main

var wsCount int
var wsTotal int
var wsPrice int
var wsQty int
var wsHalf int

func main() {
	wsCount++
	wsTotal = wsPrice * wsQty
	wsHalf = wsTotal / 2
}
