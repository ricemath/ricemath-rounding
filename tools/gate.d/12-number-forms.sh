step "Python number forms: generated entry points and scalar coverage"
python3 -I tools/gen_python_forms.py --check
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
python3 -I python/tests/test_number_forms.py

step "JavaScript number forms: generated files and table examples"
python3 -I tools/gen_wasm_forms.py --check
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-rounding-wasm
node --test wasm/tests/number_forms.mjs wasm/tests/number_forms_regression.mjs
