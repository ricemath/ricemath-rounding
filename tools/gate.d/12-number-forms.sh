step "JavaScript number forms: generated files and table examples"
python3 -I tools/gen_wasm_forms.py --check
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-rounding-wasm
node --test wasm/tests/number_forms.mjs wasm/tests/number_forms_regression.mjs
