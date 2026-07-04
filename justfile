default:
    @just --list

vectors:
    cargo xtask vectors

derive index="0" input="target/carriers.json" output="target/ziq":
    cargo ziq derive "{{index}}" "{{input}}" "{{output}}"

fetch index="0":
    cargo ziq fetch "{{index}}" target/mainnet.json

index:
    cargo ziq index

api:
    cargo ziq api

seal input="target/ziq.cbor" output="target/sealed":
    PATH="$(dirname "$(rustup which --toolchain 1.89.0 cargo)"):$PATH" RISC0_PROVER=ipc cargo run --locked -p ziq_cli --no-default-features --features seal -- seal "{{input}}" "{{output}}"

verify input="target/ziq.cbor" carriers="target/carriers.json":
    cargo ziq verify "{{input}}" "{{carriers}}"

check:
    cargo fmt --all -- --check
    cargo check --locked -p ziq_cli -p ziq_wasm -p xtask
    cargo xtask vectors

archive_verify:
    cargo run --release --locked -p xtask -- verify-archive

archive_view:
    python3 -m http.server 8745 --bind 127.0.0.1 --directory spec/synthetic

archive_build:
    cargo run --release --locked -p xtask -- archive

archive_compare:
    cargo run --release --locked -p xtask -- verify-archive target/synthetic

wasm:
    cargo check --locked -p ziq_wasm --target wasm32-unknown-unknown

proof x="22" y="34":
    cargo ziq proof 0 target/carriers.json "{{x}}" "{{y}}" > target/pixel.json
    cargo ziq check-pixel target/ziq.cbor target/pixel.json "{{x}}" "{{y}}"

check_seal:
    PATH="$(dirname "$(rustup which --toolchain 1.89.0 cargo)"):$PATH" cargo run --locked -p xtask --features seal -- vectors

bench runs="17":
    cargo ziq bench 0 target/carriers.json --runs "{{runs}}"

lint:
    cargo clippy --locked -p xtask -p ziq_cli -- -D warnings
