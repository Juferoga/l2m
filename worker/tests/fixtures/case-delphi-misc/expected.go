package main

import (
	"log"
	"math"
	"strconv"
	"strings"
)

var s string
var t string
var n int
var k int
var x float64
var ok bool
var c string
var e *DelphiException

type DelphiException struct {
	message string
}

func (self *DelphiException) create(msg string) {
	self.message = msg
}

func swap(a int, b int) {
	var tmp int
	tmp = a
	a = b
	b = tmp
}

func fact(n2 int) int {
	var result int
	if n2 <= 1 {
		result = 1
	} else {
		result = n2 * fact(n2-1)
	}
	return result
}

func sign(v int) int {
	var result int
	result = 0
	if v > 0 {
		return 1
	}
	if v < 0 {
		result = -1
		return result
	}
	return result
}

func main() {
	log.SetFlags(0)
	s = "Hola"
	t = strings.ToUpper(s) + " " + s[1:4]
	n = len(t)
	k = strings.Index(t, "LA") + 1
	x = float64(n) / 4
	ok = n%2 == 0 && k != 0
	c = s[0:1]
	log.Printf("%s %v %.3f %s", s, n, x, strings.ToUpper(strconv.FormatBool(ok)))
	if c >= "A" && c <= "Z" || c == "h" {
		log.Println("Mayuscula")
	}
	for n = 10; n >= 1; n-- {
		if n == 5 {
			continue
		}
		if n == 2 {
			break
		}
		log.Printf("%v", n)
	}
	k = atoi("42") / 5
	log.Printf("%v %s", fact(5), strconv.FormatFloat(math.Sqrt(16.0), 'g', 15, 64))
	log.Printf("%d de %s: %.2f", k, s, x)
	swap(n, k)
	switch sign(-3) {
	case -1:
		log.Println("neg")
	case 0:
		log.Println("cero")
	case 1:
		log.Println("pos")
	}
	{
		var capturada2 any
		func() {
			defer func() {
				if recovered := recover(); recovered != nil {
					capturada2 = recovered
				}
			}()
			k = k / n
		}()
		if capturada2 != nil {
			if asDelphiExceptionCaught(capturada2) != nil {
				e = asDelphiExceptionCaught(capturada2)
				log.Println("Error")
			}
		}
	}
	{
		var pendiente3 any
		func() {
			defer func() { pendiente3 = recover() }()
			log.Println("cuerpo")
		}()
		log.Println("fin")
		if pendiente3 != nil {
			panic(pendiente3)
		}
	}
	// TODO(legacy2modern): DELPHI-GOTO goto Fin
}

func asDelphiExceptionCaught(thrown any) *DelphiException {
	switch value := thrown.(type) {
	case *DelphiException:
		return value
	}
	return nil
}

func atoi(text string) int {
	value, err := strconv.Atoi(strings.TrimSpace(text))
	if err != nil {
		return 0
	}
	return value
}
