package main

import "log"

var wsI int
var wsSum int

func showSum() {
	log.Printf("%v", wsSum)
}

func main() {
	log.SetFlags(0)
	for wsI = 1; wsI <= 10; wsI++ {
		wsSum += wsI
	}
	for range 3 {
		showSum()
	}
}
