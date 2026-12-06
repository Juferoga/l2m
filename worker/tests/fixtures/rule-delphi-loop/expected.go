package main

var i int
var sum int
var n int

func main() {
	for i = 1; i <= 10; i++ {
		sum += i
	}
	for sum > 0 {
		sum--
	}
	for {
		n++
		if n >= 5 {
			break
		}
	}
}
