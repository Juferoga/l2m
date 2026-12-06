package main

import "log"

// TODO(legacy2modern): DELPHI-POINTER PNode = ^TNode;
// TODO(legacy2modern): DELPHI-CLASS TNode = record Value : Integer; Next : PNode; end;
// TODO(legacy2modern): DELPHI-POINTER Head : PNode;

var counter *Counter
var total int

type Counter struct {
	count int
}

func (self *Counter) increment() {
	self.count++
}

func main() {
	log.SetFlags(0)
	total = 0
	// TODO(legacy2modern): DELPHI-POINTER New(Head)
	// TODO(legacy2modern): DELPHI-POINTER Head^.Value := 42
	// TODO(legacy2modern): DELPHI-WITH with Head^ do Value := Value + 1
	counter = newCounter()
	counter.increment()
	total++
	// TODO(legacy2modern): DELPHI-ASM asm nop end
	log.Printf("Total: %v", total)
	// TODO(legacy2modern): DELPHI-POINTER Dispose(Head)
}

func newCounter() *Counter {
	created := &Counter{}
	return created
}
