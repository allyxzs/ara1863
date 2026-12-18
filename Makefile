.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1863 demo
serve: build
	./bin/ara1863 serve
grafico: build
	./bin/ara1863 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1863 grafico /tmp/ara1863-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1863-grafico-check.svg
	./bin/ara1863 demo > /dev/null
	./bin/ara1863 roads exemplo/roads.json > /dev/null
clean:
	cargo clean
