SERVIDOR ?=
GENERADOR ?=
DESPLEGADO ?= http://127.0.0.1:28080
DESECHABLE ?= http://127.0.0.1:58080
LOCAL_DESPLEGADO ?= 48280
LOCAL_DESECHABLE ?= 48580
CONCURRENCIAS ?= 1 2 4 8
VUS_FRIA ?= 24
C ?= 2
UMBRAL_E2E_P99 ?= 1500
MYSQL_DESECHABLE ?= l2mload-mysql-1

export SERVIDOR GENERADOR UMBRAL_E2E_P99

.PHONY: hosts sync tunel tunel-stop desechable-up desechable-down base lectura-desplegado lectura caliente fria escalado escalado-moderado escalado-saturado fria-ligera proyecto proyecto-saturado ratelimit ratelimit-replicas consolidar todo

hosts:
	@test -n "$(SERVIDOR)" || { echo "define SERVIDOR con el host SSH del servidor de pruebas" >&2; exit 2; }
	@test -n "$(GENERADOR)" || { echo "define GENERADOR con el host SSH del generador de carga" >&2; exit 2; }

sync: hosts
	ssh $(GENERADOR) 'mkdir -p ~/l2m-k6/out'
	rsync -a --exclude out ./ $(GENERADOR):l2m-k6/

tunel: hosts
	ssh -f -N -o ExitOnForwardFailure=yes -o ServerAliveInterval=15 -L 127.0.0.1:$(LOCAL_DESPLEGADO):127.0.0.1:28080 -L 127.0.0.1:$(LOCAL_DESECHABLE):127.0.0.1:58080 $(SERVIDOR)
	ssh -f -N -o ExitOnForwardFailure=yes -o ServerAliveInterval=15 -R 127.0.0.1:28080:127.0.0.1:$(LOCAL_DESPLEGADO) -R 127.0.0.1:58080:127.0.0.1:$(LOCAL_DESECHABLE) $(GENERADOR)

tunel-stop:
	-pkill -f 'ssh -f -N .*127.0.0.1:$(LOCAL_DESPLEGADO):127.0.0.1:28080'
	-pkill -f 'ssh -f -N .*-R 127.0.0.1:28080:127.0.0.1:$(LOCAL_DESPLEGADO)'

desechable-up:
	./desechable.sh up

desechable-down:
	./desechable.sh down

base: sync
	PROYECTO=l2m DURACION=60s ./run.sh base base-desplegado $(DESPLEGADO)
	PROYECTO=l2mload DURACION=60s ./run.sh base base-desechable $(DESECHABLE)

lectura-desplegado: sync
	PROYECTO=l2m ./run.sh lectura lectura-desplegado $(DESPLEGADO)

lectura: sync
	PROYECTO=l2mload MYSQL=$(MYSQL_DESECHABLE) ./run.sh lectura lectura-desechable $(DESECHABLE)

caliente: sync
	PROYECTO=l2mload MYSQL=$(MYSQL_DESECHABLE) ./run.sh cache_caliente caliente $(DESECHABLE)

fria: sync
	PROYECTO=l2mload MYSQL=$(MYSQL_DESECHABLE) VUS=$(VUS_FRIA) ./run.sh cache_fria fria-c$(C)-v$(VUS_FRIA) $(DESECHABLE)

escalado: sync
	for c in $(CONCURRENCIAS); do \
		./desechable.sh workers $$c 1 && \
		PROYECTO=l2mload MYSQL=$(MYSQL_DESECHABLE) VUS=$(VUS_FRIA) ./run.sh cache_fria fria-c$$c-v$(VUS_FRIA) $(DESECHABLE) ; \
	done

escalado-moderado:
	$(MAKE) escalado CONCURRENCIAS="1 2 4 8" VUS_FRIA=24

escalado-saturado:
	$(MAKE) escalado CONCURRENCIAS="1 2 4 8 16" VUS_FRIA=96 UMBRAL_E2E_P99=60000

fria-ligera:
	./desechable.sh workers 2 1
	$(MAKE) fria C=2 VUS_FRIA=4

proyecto: sync
	PROYECTO=l2mload MYSQL=$(MYSQL_DESECHABLE) ./run.sh proyecto proyecto $(DESECHABLE)

proyecto-saturado: sync
	PROYECTO=l2mload MYSQL=$(MYSQL_DESECHABLE) VUS=12 DURACION=30s ./run.sh proyecto proyecto-v12 $(DESECHABLE)

ratelimit: sync
	PROYECTO=l2m ./run.sh rate_limit ratelimit-desplegado $(DESPLEGADO)

ratelimit-replicas:
	./replicas.sh up
	./replicas.sh correr ratelimit-dos-replicas; c=$$?; ./replicas.sh down; exit $$c

consolidar:
	python3 consolidar.py

todo: base lectura-desplegado lectura caliente escalado-moderado escalado-saturado fria-ligera proyecto proyecto-saturado ratelimit consolidar
