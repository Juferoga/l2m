package main

import "log"

var wsName string
var wsBalance string

func main() {
	log.SetFlags(0)
	log.Printf("CLIENTE: %s SALDO: %s", wsName, wsBalance)
}
