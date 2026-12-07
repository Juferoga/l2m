package main

import "log"

var total int

func main() {
	log.SetFlags(0)
	if total > 100 {
		log.Println("Alto")
	} else {
		log.Println("Bajo")
		total = 0
	}
}
