.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1875 demo
grafico: build
	./bin/ara1875 grafico assets/grafico.svg
serve: build
	./bin/ara1875 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1875 grafico /tmp/ara1875-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1875-grafico-check.svg
	./bin/ara1875 demo > /dev/null
	./bin/ara1875 plan exemplo/segments.json > /dev/null
clean:
	cargo clean
