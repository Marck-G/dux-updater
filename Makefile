install:
	./install.sh

build:
	rm -rf release
	mkdir release
	cargo build --release --target x86_64-unknown-linux-gnu
	cp target/release/duckdns-updater ./release/duckdns-updater

cross_build:
	rm -rf release
	mkdir release
	cargo install cross
	# for x86_64
	cross build --release --target x86_64-unknown-linux-gnu --workspace
	cp target/x86_64-unknown-linux-gnu/release/duckdns-updater ./release/duckdns-updater
	# for arm64
	cross build --release --target aarch64-unknown-linux-gnu --workspace
	cp target/aarch64-unknown-linux-gnu/release/duckdns-updater ./release/duckdns-updater-arm64
	# for armv7
	cross build --release --target armv7-unknown-linux-gnu --workspace
	cp target/armv7-unknown-linux-gnu/release/duckdns-updater ./release/duckdns-updater-armv7

.PHONY: install build cross_build
