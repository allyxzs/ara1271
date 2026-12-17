.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1271 demo
serve: build
	./bin/ara1271 serve
grafico: build
	./bin/ara1271 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1271 grafico /tmp/ara1271-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1271-grafico-check.svg
	./bin/ara1271 demo > /dev/null
	./bin/ara1271 diagnose exemplo/funnel.json > /dev/null
clean:
	cargo clean
