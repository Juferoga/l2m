package main

import "log"

var total string

func main() {
	log.SetFlags(0)
	log.Printf("Total: %s", total)
	log.Println("Listo")
}
