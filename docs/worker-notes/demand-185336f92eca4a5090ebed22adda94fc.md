Plan: port src/format.rs and src/multiple.rs to go/format.go, go/multiple.go with math/big; reuse digits helpers of decimals.go.
Then write replay and ported tests, TestEveryRustFunctionHasAGoFunction; run go test and tools/gate.sh.
