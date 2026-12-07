BUILD ?= build
FPC ?= fpc
FPCFLAGS ?= -Mdelphi -v0
SOURCES := facturacion.pas impuestos.pas descuentos.pas
STANDALONE := $(wildcard standalone/*.pas)

.PHONY: build run standalone run-standalone clean

build: $(BUILD)/facturacion

$(BUILD)/facturacion: $(SOURCES)
	mkdir -p $(BUILD)/units
	$(FPC) $(FPCFLAGS) -FU$(BUILD)/units -o$(BUILD)/facturacion facturacion.pas

run: build
	@$(BUILD)/facturacion

standalone:
	mkdir -p $(BUILD)/standalone/units
	for f in $(STANDALONE); do $(FPC) $(FPCFLAGS) -FU$(BUILD)/standalone/units -o$(BUILD)/standalone/$$(basename $$f .pas) $$f || exit 1; done

run-standalone: standalone
	@for f in $(STANDALONE); do n=$$(basename $$f .pas); echo "== $$n"; $(BUILD)/standalone/$$n; done

clean:
	rm -rf $(BUILD)
