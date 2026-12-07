.PHONY: runner-image equivalence equivalence-projects images-arm64 images-arm64-check pq-check docs-serve docs-build docs-stop login-local login-local-down

runner-image:
	$(MAKE) -C tools/equivalence image

equivalence:
	$(MAKE) -C tools/equivalence equivalence

equivalence-projects:
	$(MAKE) -C tools/equivalence equivalence-projects

ARM64_COMPONENTS ?= api worker front
ARM64_TAG ?= arm64-test

images-arm64:
	@for c in $(ARM64_COMPONENTS); do \
		echo "==> legacy2modern/$$c:$(ARM64_TAG) (linux/arm64)"; \
		docker buildx build --platform linux/arm64 --load -t legacy2modern/$$c:$(ARM64_TAG) $$c || exit 1; \
	done

images-arm64-check:
	docker run --rm --platform linux/arm64 --entrypoint java legacy2modern/api:$(ARM64_TAG) -version
	docker run --rm --platform linux/arm64 legacy2modern/worker:$(ARM64_TAG) version

pq-check:
	tools/pq/check.sh $(or $(HOST),l2m.juferoga.pro)

DOCS_IMAGE ?= squidfunk/mkdocs-material:9
DOCS_PORT ?= 8000
DOCS_RUN = docker run --rm -e NO_MKDOCS_2_WARNING=1 -v "$(CURDIR)":/docs -w /docs/docs

docs-serve: docs-stop
	$(DOCS_RUN) -d --name l2m-docs -p 127.0.0.1:$(DOCS_PORT):8000 $(DOCS_IMAGE) serve --dev-addr=0.0.0.0:8000 --livereload
	@echo "Documentación en http://127.0.0.1:$(DOCS_PORT)"

docs-build:
	$(DOCS_RUN) $(DOCS_IMAGE) build --strict

docs-stop:
	-@docker rm -f l2m-docs >/dev/null 2>&1 || true

login-local:
	deploy/local/login.sh

login-local-down:
	deploy/local/login.sh --down
