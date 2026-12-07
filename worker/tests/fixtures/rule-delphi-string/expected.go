package main

import "fmt"

var msg string
var total int
var line string
var name string
var age int

func main() {
	msg = fmt.Sprintf("Total: %v items", total)
	line = fmt.Sprintf("%s tiene %d años", name, age)
}
