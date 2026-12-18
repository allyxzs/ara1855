.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1855 demo
grafico: build
	./bin/ara1855 grafico assets/grafico.svg
serve: build
	./bin/ara1855 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1855 grafico /tmp/ara1855-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1855-grafico-check.svg
	./bin/ara1855 demo > /dev/null
	./bin/ara1855 plan exemplo/plano.json > /dev/null
clean:
	cargo clean
