package main

import "log"

var wsCode int

func main() {
	log.SetFlags(0)
	switch {
	case wsCode == 1:
		log.Println("ALTA")
	case wsCode >= 2 && wsCode <= 4:
		log.Println("MEDIA")
	default:
		log.Println("BAJA")
	}
}
