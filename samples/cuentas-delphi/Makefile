BUILD ?= build
FPC ?= fpc
FPCFLAGS ?= -Mdelphi -v0
SOURCES := banco.pas cuentas.pas informes.pas tarifas.pas

.PHONY: build run clean

build: $(BUILD)/banco

$(BUILD)/banco: $(SOURCES)
	mkdir -p $(BUILD)/units
	$(FPC) $(FPCFLAGS) -FU$(BUILD)/units -o$(BUILD)/banco banco.pas

run: build
	@$(BUILD)/banco

clean:
	rm -rf $(BUILD)
