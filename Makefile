# ARA 655 — Renomeador em Massa
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara655 demo

serve: build
	./bin/ara655 serve

grafico: build
	./bin/ara655 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara655 demo > /dev/null
	./bin/ara655 previa exemplo/lote.json > /dev/null
	./bin/ara655 grafico /tmp/ara655-grafico-check.svg
	diff assets/grafico.svg /tmp/ara655-grafico-check.svg

clean:
	cargo clean
