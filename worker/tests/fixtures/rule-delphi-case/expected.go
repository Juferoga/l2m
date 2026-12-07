package main

import "log"

var code int

func main() {
	log.SetFlags(0)
	switch {
	case code == 1:
		log.Println("Uno")
	case code == 2 || code == 3:
		log.Println("Dos o tres")
	case code >= 4 && code <= 9:
		log.Println("Varios")
	default:
		log.Println("Otro")
	}
}
