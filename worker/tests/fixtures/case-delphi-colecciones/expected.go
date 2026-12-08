package main

import (
	"fmt"
	"log"
	"sort"
	"strconv"
	"strings"
)

var li *RtlLista[int]
var ls *RtlLista[string]
var lf *RtlLista[float64]
var o *RtlLista[*Item]
var d *RtlDiccionario[string, int]
var grupos *RtlDiccionario[int, *RtlLista[int]]
var l64 *RtlLista[int]
var dd *RtlDiccionario[string, float64]
var dk *RtlDiccionario[int, string]
var fila [3]*RtlLista[int]
var hojas []*RtlDiccionario[string, int]
var it *Item
var i int
var v int
var s string
var t string
var coleccion *RtlLista[int]
var posicion int
var coleccion2 *RtlLista[int]
var posicion2 int
var coleccion3 *RtlLista[string]
var posicion3 int
var posicion4 int
var elemento *Item
var posicion5 int
var posicion6 int
var elemento2 *Item
var posicion7 int
var elemento3 *Item
var liberados *RtlLista[*Item]
var posicion8 int
var elemento4 *Item
var coleccion4 *RtlLista[*Item]
var posicion9 int
var liberados2 *RtlLista[*Item]
var posicion10 int
var elemento5 *Item
var posicion11 int
var elemento6 *Item
var liberados3 *RtlLista[*Item]
var posicion12 int
var elemento7 *Item
var liberados4 *RtlLista[*Item]
var posicion13 int
var elemento8 *Item
var liberados5 *RtlLista[*Item]
var posicion14 int
var elemento9 *Item
var encontrado bool
var encontrado2 bool

type ItemVirtual interface {
	destroy()
}

type Item struct {
	vtItem ItemVirtual
	n      int
}

func (self *Item) create(an int) {
	self.n = an
}

func (self *Item) destroy() {
	log.Printf("free %v", self.n)
}

func suma(lista *RtlLista[int]) int {
	var result int
	var v2 int
	var coleccion5 *RtlLista[int]
	var posicion15 int
	result = 0
	coleccion5 = lista
	posicion15 = 0
	for posicion15 < coleccion5.count() {
		v2 = coleccion5.get(posicion15)
		posicion15++
		result += v2
	}
	return result
}

func volcar(tabla *RtlDiccionario[string, int]) {
	var p *RtlPar[string, int]
	var orden *RtlCadenas
	var coleccion5 *RtlDiccionario[string, int]
	var posicion15 int
	orden = newRtlCadenas()
	coleccion5 = tabla
	posicion15 = 0
	for posicion15 < coleccion5.count() {
		p = coleccion5.pairAt(posicion15)
		posicion15++
		orden.add(fmt.Sprintf("%s=%v", p.key(), p.value()))
	}
	orden.sort()
	log.Printf("%v %s", tabla.count(), orden.commaText())
}

func resizeItemArray(source []*RtlDiccionario[string, int], length int) []*RtlDiccionario[string, int] {
	var result []*RtlDiccionario[string, int]
	var count int
	var position int
	result = make([]*RtlDiccionario[string, int], length)
	count = len(source)
	if count > length {
		count = length
	}
	for position = 0; position <= count-1; position++ {
		result[position] = source[position]
	}
	return result
}

func main() {
	log.SetFlags(0)
	li = newRtlLista[int]()
	li.add(5)
	li.add(3)
	log.Printf("%v", li.add(9))
	li.insert(0, 7)
	li.insert(4, 1)
	s = ""
	coleccion = li
	posicion = 0
	for posicion < coleccion.count() {
		i = coleccion.get(posicion)
		posicion++
		s = fmt.Sprintf("%s%v ", s, i)
	}
	log.Printf("%s", s)
	li.sort()
	s = ""
	coleccion2 = li
	posicion2 = 0
	for posicion2 < coleccion2.count() {
		i = coleccion2.get(posicion2)
		posicion2++
		s = fmt.Sprintf("%s%v ", s, i)
	}
	log.Printf("%s%v %v", s, li.count(), suma(li))
	log.Printf("%v %v %s %v %v", li.indexOf(9), li.indexOf(4), strings.ToUpper(strconv.FormatBool(li.contains(3))), li.remove(5), li.remove(42))
	li.exchange(0, 1)
	li.delete(0)
	li.set(0, 11)
	li.set(1, li.get(1)+100)
	log.Printf("%v %v %v", li.get(0), li.get(1), li.count())
	li.clear()
	log.Printf("%v", li.count())
	ls = newRtlLista[string]()
	ls.add("b")
	ls.add("B")
	ls.add("a")
	ls.add("_")
	ls.sort()
	s = ""
	coleccion3 = ls
	posicion3 = 0
	for posicion3 < coleccion3.count() {
		t = coleccion3.get(posicion3)
		posicion3++
		s = s + t + " "
	}
	log.Printf("%s%v %v", s, ls.indexOf("A"), ls.indexOf("a"))
	lf = newRtlLista[float64]()
	lf.add(2.5)
	lf.add(-1.25)
	lf.sort()
	log.Printf("%.2f %.2f", lf.get(0), lf.get(1))
	o = newRtlLista[*Item](true)
	o.add(newItemCreate(1))
	o.add(newItemCreate(2))
	o.add(newItemCreate(3))
	o.add(newItemCreate(4))
	log.Println("delete")
	posicion4 = 0
	if o.owns() {
		elemento = o.get(posicion4)
		o.delete(posicion4)
		if elemento != nil {
			elemento.vtItem.destroy()
		}
	} else {
		o.delete(posicion4)
	}
	log.Println("remove")
	it = o.get(0)
	posicion5 = o.indexOf(it)
	if posicion5 >= 0 {
		posicion6 = posicion5
		if o.owns() {
			elemento2 = o.get(posicion6)
			o.delete(posicion6)
			if elemento2 != nil {
				elemento2.vtItem.destroy()
			}
		} else {
			o.delete(posicion6)
		}
	}
	log.Println("set")
	posicion7 = 0
	elemento3 = o.get(posicion7)
	o.set(posicion7, newItemCreate(5))
	if o.owns() {
		if elemento3 != nil {
			elemento3.vtItem.destroy()
		}
	}
	log.Println("exchange")
	o.exchange(0, 1)
	log.Printf("%v%v%v%s", o.get(0).n, o.get(1).n, o.count(), strings.ToUpper(strconv.FormatBool(o.owns())))
	log.Println("clear")
	if o.owns() {
		liberados = newRtlLista[*Item]()
		posicion8 = 0
		for posicion8 < o.count() {
			liberados.add(o.get(posicion8))
			posicion8++
		}
		o.clear()
		posicion8 = 0
		for posicion8 < liberados.count() {
			elemento4 = liberados.get(posicion8)
			if elemento4 != nil {
				elemento4.vtItem.destroy()
			}
			posicion8++
		}
	} else {
		o.clear()
	}
	o.add(newItemCreate(6))
	o.add(newItemCreate(7))
	s = ""
	coleccion4 = o
	posicion9 = 0
	for posicion9 < coleccion4.count() {
		it = coleccion4.get(posicion9)
		posicion9++
		s = fmt.Sprintf("%s%v ", s, it.n)
	}
	log.Printf("%s", s)
	log.Println("free")
	if o != nil {
		if o.owns() {
			liberados2 = newRtlLista[*Item]()
			posicion10 = 0
			for posicion10 < o.count() {
				liberados2.add(o.get(posicion10))
				posicion10++
			}
			o.clear()
			posicion10 = 0
			for posicion10 < liberados2.count() {
				elemento5 = liberados2.get(posicion10)
				if elemento5 != nil {
					elemento5.vtItem.destroy()
				}
				posicion10++
			}
		}
	}
	o = newRtlLista[*Item](false)
	it = newItemCreate(8)
	o.add(it)
	posicion11 = 0
	if o.owns() {
		elemento6 = o.get(posicion11)
		o.delete(posicion11)
		if elemento6 != nil {
			elemento6.vtItem.destroy()
		}
	} else {
		o.delete(posicion11)
	}
	if o != nil {
		if o.owns() {
			liberados3 = newRtlLista[*Item]()
			posicion12 = 0
			for posicion12 < o.count() {
				liberados3.add(o.get(posicion12))
				posicion12++
			}
			o.clear()
			posicion12 = 0
			for posicion12 < liberados3.count() {
				elemento7 = liberados3.get(posicion12)
				if elemento7 != nil {
					elemento7.vtItem.destroy()
				}
				posicion12++
			}
		}
	}
	log.Printf("noowns %v", it.n)
	if it != nil {
		it.vtItem.destroy()
	}
	o = newRtlLista[*Item](true)
	o.setOwns(false)
	o.add(newItemCreate(9))
	if o.owns() {
		liberados4 = newRtlLista[*Item]()
		posicion13 = 0
		for posicion13 < o.count() {
			liberados4.add(o.get(posicion13))
			posicion13++
		}
		o.clear()
		posicion13 = 0
		for posicion13 < liberados4.count() {
			elemento8 = liberados4.get(posicion13)
			if elemento8 != nil {
				elemento8.vtItem.destroy()
			}
			posicion13++
		}
	} else {
		o.clear()
	}
	o.setOwns(true)
	o.add(newItemCreate(10))
	if o != nil {
		if o.owns() {
			liberados5 = newRtlLista[*Item]()
			posicion14 = 0
			for posicion14 < o.count() {
				liberados5.add(o.get(posicion14))
				posicion14++
			}
			o.clear()
			posicion14 = 0
			for posicion14 < liberados5.count() {
				elemento9 = liberados5.get(posicion14)
				if elemento9 != nil {
					elemento9.vtItem.destroy()
				}
				posicion14++
			}
		}
	}
	d = newRtlDiccionario[string, int]()
	d.add("uno", 1)
	d.add("dos", 2)
	d.addOrSet("uno", 11)
	d.addOrSet("tres", 3)
	log.Printf("%v %v %v %s%s", d.count(), d.get("uno"), d.get("dos"), strings.ToUpper(strconv.FormatBool(d.containsKey("dos"))), strings.ToUpper(strconv.FormatBool(d.containsKey("DOS"))))
	d.set("dos", 22)
	d.set("uno", 12)
	log.Printf("%v", d.get("dos"))
	v = 99
	encontrado = d.containsKey("zz")
	if encontrado {
		v = d.get("zz")
	} else {
		v = 0
	}
	if encontrado {
		log.Printf("zz %v", v)
	} else {
		log.Printf("sin zz %v", v)
	}
	encontrado2 = d.containsKey("tres")
	if encontrado2 {
		v = d.get("tres")
	} else {
		v = 0
	}
	if encontrado2 {
		log.Printf("tres %v", v)
	}
	volcar(d)
	d.remove("tres")
	d.remove("nada")
	volcar(d)
	d.clear()
	log.Printf("%v", d.count())
	l64 = newRtlLista[int]()
	i = 7
	l64.add(i)
	l64.add(1)
	l64.add(2)
	l64.set(0, i+1)
	l64.set(2, 3)
	log.Printf("%v %v %s %v %v", l64.get(0), l64.indexOf(1), strings.ToUpper(strconv.FormatBool(l64.contains(3))), l64.remove(1), l64.count())
	lf = newRtlLista[float64]()
	lf.add(float64(i))
	lf.add(1)
	lf.insert(0, 2)
	lf.set(1, float64(i+1))
	log.Printf("%.1f %.1f %v %s", lf.get(0), lf.get(1), lf.indexOf(1), strings.ToUpper(strconv.FormatBool(lf.contains(2))))
	dd = newRtlDiccionario[string, float64]()
	dd.add("a", 0)
	dd.set("a", float64(i))
	dd.addOrSet("b", 2)
	log.Printf("%.1f %.1f %v", dd.get("a"), dd.get("b"), dd.count())
	dk = newRtlDiccionario[int, string]()
	dk.add(1, "uno")
	dk.addOrSet(i, "siete")
	dk.set(1, "UNO")
	log.Printf("%s %s %s %v", dk.get(1), strings.ToUpper(strconv.FormatBool(dk.containsKey(i))), strings.ToUpper(strconv.FormatBool(dk.containsKey(2))), dk.count())
	dk.remove(1)
	log.Printf("%v", dk.count())
	for i = 1; i <= 3; i++ {
		fila[i-1] = newRtlLista[int]()
		fila[i-1].add(i * 10)
	}
	log.Printf("%v", fila[0].get(0)+fila[1].get(0)+fila[2].get(0))
	for i = 1; i <= 3; i++ {
	}
	hojas = resizeItemArray(hojas, 2)
	hojas[0] = newRtlDiccionario[string, int]()
	hojas[1] = newRtlDiccionario[string, int]()
	hojas[0].add("x", 1)
	hojas[1].add("y", 2)
	hojas[1].set("y", 5)
	log.Printf("%v %v", hojas[0].get("x")+hojas[1].get("y"), len(hojas))
	it = newItemCreate(50)
	log.Println("TItem")
	if it != nil {
		it.vtItem.destroy()
	}
	grupos = newRtlDiccionario[int, *RtlLista[int]]()
	for i = 1; i <= 6; i++ {
		if !grupos.containsKey(i % 2) {
			grupos.add(i%2, newRtlLista[int]())
		}
		grupos.get(i % 2).add(i)
	}
	log.Printf("%v %v %v", suma(grupos.get(0)), suma(grupos.get(1)), grupos.get(1).count())
}

func newItemCreate(an int) *Item {
	created := &Item{}
	created.vtItem = created
	created.create(an)
	return created
}

func rtlFallo(clase string, mensaje string) {
	panic(clase + ": " + mensaje)
}

type RtlCadenas struct {
	items    []string
	isSorted bool
	dups     int
	sep      string
}

func newRtlCadenas() *RtlCadenas {
	return &RtlCadenas{sep: ","}
}

func (l *RtlCadenas) fail(message string) {
	rtlFallo("EStringListError", message)
}

func (l *RtlCadenas) check(index, limit int) {
	if index < 0 || index >= limit {
		l.fail(fmt.Sprintf("List index (%d) out of bounds", index))
	}
}

func rtlLowered(text string) string {
	out := []rune(text)
	for at, c := range out {
		if c >= 'A' && c <= 'Z' {
			out[at] = c + 32
		}
	}
	return string(out)
}

func rtlCompareText(left, right string) int {
	return strings.Compare(rtlLowered(left), rtlLowered(right))
}

func (l *RtlCadenas) find(value string) int {
	low, high := 0, len(l.items)-1
	found := false
	for low <= high {
		middle := low + (high-low)/2
		result := rtlCompareText(l.items[middle], value)
		if result < 0 {
			low = middle + 1
		} else {
			high = middle - 1
			if result == 0 {
				found = true
				if l.dups != 1 {
					low = middle
				}
			}
		}
	}
	if found {
		return low
	}
	return -1 - low
}

func (l *RtlCadenas) count() int {
	return len(l.items)
}

func (l *RtlCadenas) get(index int) string {
	l.check(index, len(l.items))
	return l.items[index]
}

func (l *RtlCadenas) set(index int, value string) {
	if l.isSorted {
		l.fail("Operation not allowed on sorted list")
	}
	l.check(index, len(l.items))
	l.items[index] = value
}

func (l *RtlCadenas) add(value string) int {
	if !l.isSorted {
		l.items = append(l.items, value)
		return len(l.items) - 1
	}
	found := l.find(value)
	if found >= 0 && l.dups == 0 {
		return found
	}
	if found >= 0 && l.dups == 2 {
		l.fail("String list does not allow duplicates")
	}
	at := found
	if found < 0 {
		at = -1 - found
	}
	l.items = append(l.items[:at], append([]string{value}, l.items[at:]...)...)
	return at
}

func (l *RtlCadenas) insert(index int, value string) {
	if l.isSorted {
		l.fail("Operation not allowed on sorted list")
	}
	l.check(index, len(l.items)+1)
	l.items = append(l.items[:index], append([]string{value}, l.items[index:]...)...)
}

func (l *RtlCadenas) delete(index int) {
	l.check(index, len(l.items))
	l.items = append(l.items[:index], l.items[index+1:]...)
}

func (l *RtlCadenas) clear() {
	l.items = nil
}

func (l *RtlCadenas) indexOf(value string) int {
	if l.isSorted {
		if found := l.find(value); found >= 0 {
			return found
		}
		return -1
	}
	for at, item := range l.items {
		if rtlCompareText(item, value) == 0 {
			return at
		}
	}
	return -1
}

func (l *RtlCadenas) exchange(first, second int) {
	l.check(first, len(l.items))
	l.check(second, len(l.items))
	l.items[first], l.items[second] = l.items[second], l.items[first]
}

func (l *RtlCadenas) sort() {
	sort.SliceStable(l.items, func(a, b int) bool {
		return rtlCompareText(l.items[a], l.items[b]) < 0
	})
}

func (l *RtlCadenas) text() string {
	var out strings.Builder
	for _, item := range l.items {
		out.WriteString(item)
		out.WriteString("\n")
	}
	return out.String()
}

func (l *RtlCadenas) setText(value string) {
	l.items = nil
	value = strings.ReplaceAll(strings.ReplaceAll(value, "\r\n", "\n"), "\r", "\n")
	lines := strings.Split(value, "\n")
	if lines[len(lines)-1] == "" {
		lines = lines[:len(lines)-1]
	}
	for _, line := range lines {
		l.add(line)
	}
}

func (l *RtlCadenas) joined(separator rune) string {
	if len(l.items) == 1 && l.items[0] == "" {
		return "\"\""
	}
	out := make([]string, 0, len(l.items))
	for _, item := range l.items {
		quoted := strings.ContainsFunc(item, func(c rune) bool {
			return c <= ' ' || c == '"' || c == separator
		})
		if quoted {
			item = "\"" + strings.ReplaceAll(item, "\"", "\"\"") + "\""
		}
		out = append(out, item)
	}
	return strings.Join(out, string(separator))
}

func (l *RtlCadenas) split(text string, separator rune) {
	l.items = nil
	value := []rune(text)
	length := len(value)
	at := 0
	first := true
	for at < length {
		if !first && value[at] == separator {
			at++
		}
		for at < length && value[at] <= ' ' {
			at++
		}
		if at < length {
			if value[at] == '"' {
				var item []rune
				end := at + 1
				for end < length && (value[end] != '"' || (end+1 < length && value[end+1] == '"')) {
					if value[end] == '"' {
						end++
					}
					item = append(item, value[end])
					end++
				}
				l.add(string(item))
				at = end + 1
			} else {
				end := at
				for end < length && value[end] > ' ' && value[end] != separator {
					end++
				}
				l.add(string(value[at:end]))
				at = end
			}
		} else if !first {
			l.add("")
		}
		for at < length && value[at] <= ' ' {
			at++
		}
		first = false
	}
}

func (l *RtlCadenas) commaText() string {
	return l.joined(',')
}

func (l *RtlCadenas) setCommaText(value string) {
	l.split(value, ',')
}

func (l *RtlCadenas) delimitedText() string {
	return l.joined([]rune(l.sep)[0])
}

func (l *RtlCadenas) setDelimitedText(value string) {
	l.split(value, []rune(l.sep)[0])
}

func (l *RtlCadenas) delimiter() string {
	return l.sep
}

func (l *RtlCadenas) setDelimiter(value string) {
	if value == "" {
		l.sep = "\x00"
	} else {
		l.sep = string([]rune(value)[0])
	}
}

func (l *RtlCadenas) name(index int) string {
	item := l.get(index)
	if at := strings.Index(item, "="); at >= 0 {
		return item[:at]
	}
	return ""
}

func (l *RtlCadenas) indexOfName(key string) int {
	for at, item := range l.items {
		if equal := strings.Index(item, "="); equal >= 0 && rtlCompareText(item[:equal], key) == 0 {
			return at
		}
	}
	return -1
}

func (l *RtlCadenas) value(key string) string {
	at := l.indexOfName(key)
	if at < 0 {
		return ""
	}
	item := l.items[at]
	return item[strings.Index(item, "=")+1:]
}

func (l *RtlCadenas) setValue(key, value string) {
	if at := l.indexOfName(key); at >= 0 {
		l.set(at, key+"="+value)
	} else {
		l.add(key + "=" + value)
	}
}

func (l *RtlCadenas) valueFromIndex(index int) string {
	item := l.get(index)
	if at := strings.Index(item, "="); at >= 0 {
		return item[at+1:]
	}
	return item
}

func (l *RtlCadenas) setValueFromIndex(index int, value string) {
	l.set(index, l.name(index)+"="+value)
}

func (l *RtlCadenas) sorted() bool {
	return l.isSorted
}

func (l *RtlCadenas) setSorted(value bool) {
	if value && !l.isSorted {
		l.sort()
	}
	l.isSorted = value
}

func (l *RtlCadenas) duplicates() int {
	return l.dups
}

func (l *RtlCadenas) setDuplicates(value int) {
	l.dups = value
}

type RtlLista[T any] struct {
	items     []T
	ownsItems bool
}

func newRtlLista[T any](owns ...bool) *RtlLista[T] {
	return &RtlLista[T]{ownsItems: len(owns) > 0 && owns[0]}
}

func (l *RtlLista[T]) check(index, limit int) {
	if index < 0 || index >= limit {
		rtlFallo("EArgumentOutOfRangeException", "Argument out of range")
	}
}

func (l *RtlLista[T]) count() int {
	return len(l.items)
}

func (l *RtlLista[T]) get(index int) T {
	l.check(index, len(l.items))
	return l.items[index]
}

func (l *RtlLista[T]) set(index int, value T) {
	l.check(index, len(l.items))
	l.items[index] = value
}

func (l *RtlLista[T]) add(value T) int {
	l.items = append(l.items, value)
	return len(l.items) - 1
}

func (l *RtlLista[T]) insert(index int, value T) {
	l.check(index, len(l.items)+1)
	l.items = append(l.items[:index], append([]T{value}, l.items[index:]...)...)
}

func (l *RtlLista[T]) delete(index int) {
	l.check(index, len(l.items))
	l.items = append(l.items[:index], l.items[index+1:]...)
}

func (l *RtlLista[T]) clear() {
	l.items = nil
}

func (l *RtlLista[T]) indexOf(value T) int {
	for at, item := range l.items {
		if any(item) == any(value) {
			return at
		}
	}
	return -1
}

func (l *RtlLista[T]) contains(value T) bool {
	return l.indexOf(value) >= 0
}

func (l *RtlLista[T]) remove(value T) int {
	at := l.indexOf(value)
	if at >= 0 {
		l.items = append(l.items[:at], l.items[at+1:]...)
	}
	return at
}

func (l *RtlLista[T]) exchange(first, second int) {
	l.check(first, len(l.items))
	l.check(second, len(l.items))
	l.items[first], l.items[second] = l.items[second], l.items[first]
}

func (l *RtlLista[T]) sort() {
	sort.SliceStable(l.items, func(a, b int) bool {
		switch left := any(l.items[a]).(type) {
		case int:
			return left < any(l.items[b]).(int)
		case int64:
			return left < any(l.items[b]).(int64)
		case float64:
			return left < any(l.items[b]).(float64)
		case string:
			return left < any(l.items[b]).(string)
		}
		return false
	})
}

func (l *RtlLista[T]) owns() bool {
	return l.ownsItems
}

func (l *RtlLista[T]) setOwns(value bool) {
	l.ownsItems = value
}

type RtlPar[K comparable, V any] struct {
	k K
	v V
}

func (p *RtlPar[K, V]) key() K {
	return p.k
}

func (p *RtlPar[K, V]) value() V {
	return p.v
}

type RtlDiccionario[K comparable, V any] struct {
	values map[K]V
	keys   []K
}

func newRtlDiccionario[K comparable, V any]() *RtlDiccionario[K, V] {
	return &RtlDiccionario[K, V]{values: map[K]V{}}
}

func (d *RtlDiccionario[K, V]) count() int {
	return len(d.keys)
}

func (d *RtlDiccionario[K, V]) get(key K) V {
	value, found := d.values[key]
	if !found {
		rtlFallo("EListError", "Dictionary key does not exist")
	}
	return value
}

func (d *RtlDiccionario[K, V]) set(key K, value V) {
	if _, found := d.values[key]; !found {
		rtlFallo("EListError", "Item not found")
	}
	d.values[key] = value
}

func (d *RtlDiccionario[K, V]) add(key K, value V) {
	if _, found := d.values[key]; found {
		rtlFallo("EListError", "Duplicates not allowed in dictionary")
	}
	d.values[key] = value
	d.keys = append(d.keys, key)
}

func (d *RtlDiccionario[K, V]) addOrSet(key K, value V) {
	if _, found := d.values[key]; !found {
		d.keys = append(d.keys, key)
	}
	d.values[key] = value
}

func (d *RtlDiccionario[K, V]) remove(key K) {
	if _, found := d.values[key]; !found {
		return
	}
	delete(d.values, key)
	for at, item := range d.keys {
		if item == key {
			d.keys = append(d.keys[:at], d.keys[at+1:]...)
			return
		}
	}
}

func (d *RtlDiccionario[K, V]) containsKey(key K) bool {
	_, found := d.values[key]
	return found
}

func (d *RtlDiccionario[K, V]) clear() {
	d.values = map[K]V{}
	d.keys = nil
}

func (d *RtlDiccionario[K, V]) pairAt(index int) *RtlPar[K, V] {
	key := d.keys[index]
	return &RtlPar[K, V]{k: key, v: d.values[key]}
}
