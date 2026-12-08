BUILD ?= build
COBC ?= cobc
PROGRAMS := CONTEO.cbl ACUMULA.cbl INFORME.cbl
COPYBOOKS := copy/CONTADOR.cpy

.PHONY: build run clean

build: $(BUILD)/conteo

$(BUILD)/conteo: $(PROGRAMS) $(COPYBOOKS)
	mkdir -p $(BUILD)
	$(COBC) -x -I copy -o $@ $(PROGRAMS)

run: build
	@$(BUILD)/conteo

clean:
	rm -rf $(BUILD)
