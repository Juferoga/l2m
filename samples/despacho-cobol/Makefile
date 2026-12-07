BUILD ?= build
COBC ?= cobc
PROGRAMS := DESPACHO.cbl SUMAR.cbl RESTAR.cbl DOBLAR.cbl
COPYBOOKS := copy/OPERANDOS.cpy

.PHONY: build run clean

build: $(BUILD)/despacho

$(BUILD)/despacho: $(PROGRAMS) $(COPYBOOKS)
	mkdir -p $(BUILD)
	$(COBC) -x -I copy -o $@ $(PROGRAMS)

run: build
	@$(BUILD)/despacho

clean:
	rm -rf $(BUILD)
