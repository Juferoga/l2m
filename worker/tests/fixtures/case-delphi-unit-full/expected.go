package utilidades

import "log"

const ROJO = 0
const VERDE = 1
const AZUL = 2

var calls = 0

func Clamp(value int, low int, high int) int {
	var result int
	calls++
	if value < low {
		result = low
	} else if value > high {
		result = high
	} else {
		result = value
	}
	return result
}

func Show(color int) {
	switch {
	case color == ROJO:
		log.Println("rojo")
	case color == VERDE:
		log.Println("verde")
	default:
		log.Println("otro")
	}
}

func helper() int {
	return calls * 2
}

func Initialize() {
	calls = 0
}
