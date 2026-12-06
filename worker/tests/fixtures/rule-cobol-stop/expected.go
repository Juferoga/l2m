package main

import "log"

var wsError int

func main() {
	log.SetFlags(0)
	if wsError > 0 {
		log.Println("ERROR")
		return
	}
	log.Println("OK")
}
