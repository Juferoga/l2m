SHELL := /bin/bash
.SHELLFLAGS := -o pipefail -ec

HERE := $(abspath $(dir $(lastword $(MAKEFILE_LIST))))
ROOT := $(abspath $(HERE)/../..)
IMAGE ?= legacy2modern/runner:corpus
FETCH_IMAGE ?= legacy2modern/corpus-fetch:local
CORPUS_DIR ?= $(HOME)/l2m-corpus/repos
REPRO_DIR ?= $(HOME)/l2m-corpus/repro
OUT ?= $(ROOT)/out
JOBS ?= 2
TARGETS ?=
ONLY ?=
TIMEOUT ?= 0

SANDBOX := --rm --network none --read-only \
	--tmpfs /tmp:rw,exec,nosuid,size=1g,mode=1777 \
	--memory 2g --cpus 2 --pids-limit 256 \
	--cap-drop ALL --security-opt no-new-privileges

FETCH_SANDBOX := --rm --read-only --user 10001:10001 \
	--tmpfs /tmp:rw,noexec,nosuid,size=256m,mode=1777 \
	--memory 1g --cpus 2 --pids-limit 128 \
	--cap-drop ALL --security-opt no-new-privileges

MOUNTS := --mount type=bind,src=$(CORPUS_DIR),dst=/corpus,readonly \
	--mount type=bind,src=$(HERE),dst=/work/corpus,readonly

.PHONY: corpus image fetch-image fetch run compare exec reduce clean-repos catalogo ejemplos

corpus: image fetch run

image:
	docker build -f $(ROOT)/tools/legacy-runner/Dockerfile -t $(IMAGE) $(ROOT)

fetch-image:
	docker build -f $(HERE)/fetch.Dockerfile -t $(FETCH_IMAGE) $(HERE)

fetch: fetch-image image
	mkdir -p $(CORPUS_DIR)
	chmod 1777 $(CORPUS_DIR)
	docker run $(SANDBOX) --mount type=bind,src=$(HERE),dst=/work/corpus,readonly $(IMAGE) \
		python3 -I /work/corpus/run.py fetch-list --manifest /work/corpus/manifest.json --only "$(ONLY)" \
	| while IFS=$$'\t' read -r name url commit exts prune; do \
		docker run $(FETCH_SANDBOX) --mount type=bind,src=$(CORPUS_DIR),dst=/repos $(FETCH_IMAGE) \
			"$$name" "$$url" "$$commit" "$$exts" "$$prune" < /dev/null; \
	done

run:
	mkdir -p $(OUT)
	rm -f $(OUT)/corpus.json $(OUT)/corpus-report.md
	docker run $(SANDBOX) $(MOUNTS) \
		-e L2M_ENGINE_BUILT="$$(docker image inspect -f '{{.Created}}' $(IMAGE))" $(IMAGE) \
		python3 -I /work/corpus/run.py run --manifest /work/corpus/manifest.json --corpus /corpus \
			--jobs $(JOBS) --targets "$(TARGETS)" --only "$(ONLY)" --timeout $(TIMEOUT) --tar \
	| tar -x -C $(OUT)
	@echo "reporte: $(OUT)/corpus-report.md"

compare:
	test -n "$(BEFORE)" && test -n "$(AFTER)"
	python3 -I $(HERE)/run.py compare "$(BEFORE)" "$(AFTER)" $(if $(JSON),--json "$(JSON)")

exec:
	docker run $(SANDBOX) $(MOUNTS) $(IMAGE) \
		python3 -I /work/corpus/run.py exec --manifest /work/corpus/manifest.json --corpus /corpus --only "$(ONLY)"

reduce:
	test -n "$(FILE)" && test -n "$(SOURCE)" && test -n "$(TARGET)" && test -n "$(KIND)"
	mkdir -p $(REPRO_DIR)
	docker run $(SANDBOX) $(MOUNTS) $(IMAGE) \
		python3 -I /work/corpus/run.py reduce --file "/corpus/$(FILE)" --source $(SOURCE) --target $(TARGET) \
			--kind $(KIND) --signature "$(SIGNATURE)" \
		> "$(REPRO_DIR)/$$(echo '$(FILE)' | tr '/ #' '___').reduced"

clean-repos:
	if [ -d $(CORPUS_DIR) ]; then \
		docker run $(FETCH_SANDBOX) --mount type=bind,src=$(CORPUS_DIR),dst=/repos --entrypoint find $(FETCH_IMAGE) \
			/repos -mindepth 1 -delete; \
		rmdir $(CORPUS_DIR); \
	fi

catalogo:
	python3 -I $(ROOT)/worker/catalogo/catalogo.py bloquear --manifest $(HERE)/manifest.json --lock $(ROOT)/worker/catalogo/catalogo.lock.json

ejemplos:
	python3 -I $(HERE)/ejemplos.py --corpus $(OUT)/corpus.json --equivalence $(OUT)/equivalence.json
