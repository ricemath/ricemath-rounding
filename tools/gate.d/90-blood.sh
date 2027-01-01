step "Blood: native packages, fresh tests, lint and exact Rust replay"
have blood || { echo "MISSING TOOL: blood"; exit 1; }
node --test tools/blood_gate.test.mjs
node tools/blood_gate.mjs
