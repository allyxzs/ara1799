.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1799 demo
serve: build
	./bin/ara1799 serve
grafico: build
	./bin/ara1799 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1799 grafico /tmp/ara1799-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1799-grafico-check.svg
	./bin/ara1799 demo > /dev/null
	./bin/ara1799 catalog exemplo/busca.json > /dev/null
clean:
	cargo clean
