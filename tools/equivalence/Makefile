SHELL := /bin/bash
.SHELLFLAGS := -o pipefail -ec

ROOT := $(abspath $(dir $(lastword $(MAKEFILE_LIST)))/../..)
IMAGE ?= legacy2modern/runner:local
OUT ?= $(ROOT)/out
JOBS ?= 2
ONLY ?=

SANDBOX := --rm --network none --read-only \
	--tmpfs /tmp:rw,exec,nosuid,size=512m,mode=1777 \
	--tmpfs /work/out:rw,noexec,nosuid,size=64m,uid=10001,gid=10001,mode=0700 \
	--memory 1g --cpus 2 --pids-limit 256 \
	--cap-drop ALL --security-opt no-new-privileges

MOUNTS := -v $(ROOT)/samples:/work/samples:ro \
	-v $(ROOT)/tools/equivalence:/work/equivalence:ro

.PHONY: image equivalence equivalence-projects shell originals expected

image:
	docker build -f $(ROOT)/tools/legacy-runner/Dockerfile -t $(IMAGE) $(ROOT)

equivalence: image
	mkdir -p $(OUT)
	find $(OUT) -mindepth 1 -delete
	docker run $(SANDBOX) $(MOUNTS) -e L2M_JOBS=$(JOBS) $(IMAGE) \
		python3 /work/equivalence/equivalence.py --tar --only "$(ONLY)" | tar -x -C $(OUT)
	@echo "reporte: $(OUT)/equivalence-report.md"

equivalence-projects: image
	mkdir -p $(OUT)
	rm -rf $(OUT)/projects $(OUT)/projects.json $(OUT)/projects-report.md
	docker run $(SANDBOX) $(MOUNTS) $(IMAGE) \
		python3 /work/equivalence/projects.py --tar | tar -x -C $(OUT)
	@echo "reporte: $(OUT)/projects-report.md"

originals: image
	docker run $(SANDBOX) $(MOUNTS) $(IMAGE) bash -c \
		'for p in /work/samples/*/; do n=$$(basename $$p); cp -r $$p /tmp/$$n; echo "== $$n"; make -s --no-print-directory -C /tmp/$$n run; done'

expected:
	for f in $(OUT)/outputs/projects/*/original-output.txt; do n=$$(basename $$(dirname $$f)); cp $$f $(ROOT)/samples/$$n/expected-output.txt; done

shell: image
	docker run -it $(SANDBOX) $(MOUNTS) $(IMAGE) bash
