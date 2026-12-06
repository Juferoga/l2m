package main

import "log"

var amount int

func main() {
	log.SetFlags(0)
	if amount > 0 {
		log.Println("VALID")
	} else {
		log.Println("INVALID")
	}
}
