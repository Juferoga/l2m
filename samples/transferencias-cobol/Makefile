BUILD ?= build
COBC ?= cobc
PROGRAMS := TRANSFER.cbl APLICAR.cbl
COPYBOOKS := copy/CUENTA.cpy copy/MOSTRAR.cpy copy/TASA.cpy copy/MOVTO.cpy

.PHONY: build run clean

build: $(BUILD)/transfer

$(BUILD)/transfer: $(PROGRAMS) $(COPYBOOKS)
	mkdir -p $(BUILD)
	$(COBC) -x -I copy -o $@ $(PROGRAMS)

run: build
	@$(BUILD)/transfer

clean:
	rm -rf $(BUILD)
