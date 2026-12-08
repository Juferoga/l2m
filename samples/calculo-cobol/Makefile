BUILD ?= build
COBC ?= cobc
PROGRAMS := CALCULAR.cbl INTERES.cbl DESCUENTO.cbl
COPYBOOKS := copy/CALCULO.cpy

.PHONY: build run clean

build: $(BUILD)/calculo

$(BUILD)/calculo: $(PROGRAMS) $(COPYBOOKS)
	mkdir -p $(BUILD)
	$(COBC) -x -I copy -o $@ $(PROGRAMS)

run: build
	@$(BUILD)/calculo

clean:
	rm -rf $(BUILD)
