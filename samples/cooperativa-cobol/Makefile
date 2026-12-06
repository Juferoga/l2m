BUILD ?= build
COBC ?= cobc
PROGRAMS := COOPMAIN.cbl ALTASOC.cbl CALCINT.cbl CIERRE.cbl
COPYBOOKS := copy/SOCIO.cpy copy/PARAMS.cpy
STANDALONE := $(wildcard standalone/*.cbl)

.PHONY: build run standalone run-standalone clean

build: $(BUILD)/coopmain

$(BUILD)/coopmain: $(PROGRAMS) $(COPYBOOKS)
	mkdir -p $(BUILD)
	$(COBC) -x -I copy -o $@ $(PROGRAMS)

run: build
	@$(BUILD)/coopmain

standalone:
	mkdir -p $(BUILD)/standalone
	for f in $(STANDALONE); do $(COBC) -x -o $(BUILD)/standalone/$$(basename $$f .cbl) $$f || exit 1; done

run-standalone: standalone
	@for f in $(STANDALONE); do n=$$(basename $$f .cbl); echo "== $$n"; $(BUILD)/standalone/$$n; done

clean:
	rm -rf $(BUILD)
