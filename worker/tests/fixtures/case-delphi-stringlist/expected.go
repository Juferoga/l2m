package main

import (
	"fmt"
	"log"
	"sort"
	"strconv"
	"strings"
)

var l *RtlCadenas
var m *RtlCadenas
var s string
var i int
var n int
var ob any
var otro any

func mostrar(titulo string, lista *RtlCadenas) {
	var i2 int
	var s2 string
	s2 = fmt.Sprintf("%s %v:", titulo, lista.count())
	for i2 = 0; i2 <= lista.count()-1; i2++ {
		s2 = s2 + " [" + lista.get(i2) + "]"
	}
	log.Printf("%s", s2)
}

func ver(sender any) {
	log.Printf("sender %s", strings.ToUpper(strconv.FormatBool(sender != nil)))
}

func unir(lista *RtlCadenas) string {
	var result string
	var s2 string
	var coleccion *RtlCadenas
	var posicion int
	result = ""
	coleccion = lista
	posicion = 0
	for posicion < coleccion.count() {
		s2 = coleccion.get(posicion)
		posicion++
		result = result + s2 + ";"
	}
	return result
}

func main() {
	log.SetFlags(0)
	l = newRtlCadenas()
	{
		var pendiente2 any
		func() {
			defer func() { pendiente2 = recover() }()
			l.add("b")
			l.add("A")
			l.add("a b")
			l.add("")
			l.add("x\"y")
			l.add("c,d")
			l.add(" lead")
			log.Printf("%s", l.commaText())
			l.setDelimiter(";")
			log.Printf("%s", l.delimitedText())
			log.Printf("%v %v %v", l.indexOf("a"), l.indexOf("B"), l.indexOf("zz"))
			l.sort()
			log.Printf("%s", l.commaText())
			l.clear()
			l.setCommaText("uno, dos \"tres cuatro\",cinco,,\"a\"\"b\" , seis")
			mostrar("comma", l)
			l.setText("l1\r\nl2\nl3\rl4\n")
			mostrar("text", l)
			l.setText("x\n\n")
			log.Printf("%v", l.count())
			l.clear()
			l.add("k=v")
			l.add("Nom=Val")
			l.add("sinigual")
			l.add("k2=v=2")
			log.Printf("%s|%s|%s|%s", l.name(0), l.name(1), l.name(2), l.name(3))
			log.Printf("%s|%s|%s|%s", l.value("K"), l.value("nom"), l.value("zz"), l.value("k2"))
			log.Printf("%s|%s|%s", l.valueFromIndex(0), l.valueFromIndex(2), l.valueFromIndex(3))
			l.setValue("k", "nuevo")
			l.setValue("otro", "o")
			log.Printf("%s", l.commaText())
			l.setValueFromIndex(0, "vfi")
			log.Printf("%s", l.commaText())
			l.clear()
			l.setSorted(true)
			l.setDuplicates(0)
			l.add("m")
			l.add("B")
			l.add("a")
			log.Printf("%v %v", l.add("b"), l.add("M"))
			log.Printf("%s", l.commaText())
			l.setDuplicates(1)
			l.add("c")
			log.Printf("%s %s", l.commaText(), strings.ToUpper(strconv.FormatBool(l.sorted())))
			l.setSorted(false)
			l.insert(0, "zz")
			l.exchange(0, 1)
			log.Printf("%s", l.commaText())
			l.setSorted(true)
			log.Printf("%s %v", l.commaText(), l.indexOf("ZZ"))
			log.Printf("%s", unir(l))
			l.clear()
			l.setSorted(true)
			l.setDuplicates(1)
			l.add("b")
			l.add("a")
			l.add("B")
			l.add("A")
			l.add("a")
			log.Printf("%s", l.commaText())
			l.setSorted(false)
			l.clear()
			l.add("x")
			l.add("y")
			l.delete(0)
			log.Printf("%s%s%v", l.get(0), l.get(0), l.count())
			l.set(0, "w")
			l.set(0, l.get(0)+"!")
			log.Printf("[%s]", l.text())
			l.clear()
			l.add("")
			log.Printf("[%s]", l.commaText())
			l.clear()
			log.Printf("[%s][%s]", l.commaText(), l.text())
			l.setCommaText("a,")
			log.Printf("%v", l.count())
			l.setDelimiter("|")
			l.setDelimitedText("p|q r|\"s|t\"")
			log.Printf("%v %s %s", l.count(), l.get(2), l.delimiter())
			m = newRtlCadenas()
			m.setText(l.text())
			m.add("extra")
			log.Printf("%v %v TStringList", m.count(), l.count())
			n = 0
			for i = 0; i <= m.count()-1; i++ {
				if strings.Index(m.get(i), "e")+1 > 0 {
					n++
				}
			}
			log.Printf("%v", n)
			m = nil
			log.Printf("%s", strings.ToUpper(strconv.FormatBool(m != nil)))
			ob = new(struct{ _ byte })
			otro = new(struct{ _ byte })
			log.Printf("%s %s %s", strings.ToUpper(strconv.FormatBool(ob == otro)), strings.ToUpper(strconv.FormatBool(ob == ob)), strings.ToUpper(strconv.FormatBool(ob != nil)))
			otro = nil
			log.Printf("%s", strings.ToUpper(strconv.FormatBool(otro != nil)))
			ver(rtlObjeto(l))
			ob = rtlObjeto(l)
			log.Printf("%s", strings.ToUpper(strconv.FormatBool(ob != nil)))
			l.add("u")
			if l.duplicates() == 1 {
				log.Println("acepta")
			} else {
				log.Println("no acepta")
			}
			if l.count() != 5 {
				panic("Assertion failed: cuenta")
			}
			s = l.get(0)
			log.Printf("%s", s)
		}()
		if pendiente2 != nil {
			panic(pendiente2)
		}
	}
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

func rtlObjeto[T any](value *T) any {
	if value == nil {
		return nil
	}
	return value
}
