.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara2047 demo
grafico: build
	./bin/ara2047 grafico assets/grafico.svg
serve: build
	./bin/ara2047 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara2047 grafico /tmp/ara2047-grafico-check.svg
	diff assets/grafico.svg /tmp/ara2047-grafico-check.svg
	./bin/ara2047 demo > /dev/null
	./bin/ara2047 check exemplo/items.json > /dev/null
clean:
	cargo clean
