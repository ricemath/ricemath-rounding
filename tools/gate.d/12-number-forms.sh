step "Python number forms: generated entry points and scalar coverage"
python3 -I tools/gen_python_forms.py --check
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
python3 -I python/tests/test_number_forms.py
