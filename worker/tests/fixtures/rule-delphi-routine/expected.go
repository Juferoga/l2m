package main

import "log"

func square(x int) int {
	return x * x
}

func show(value int) {
	log.Printf("%v", value)
}

func main() {
	log.SetFlags(0)
}
