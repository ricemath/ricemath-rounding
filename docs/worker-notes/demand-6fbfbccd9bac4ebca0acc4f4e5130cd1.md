I will check the plan and permitted sources before changing binding tests.
I will replay the existing fresh-point TSV by path in each requested binding.
I will check errors and C buffer capacities, then run the focused tests and gate.
I will keep production code and generated fixture data unchanged.
The existing replay tests use the main fixtures only. The C contract leaves needed unchanged on a short buffer; I will preserve that contract and check the queried size plus all four capacities.
Python fresh-point and input-error tests are written. The first run needs the C library built. Go pure and cgo tests now read the TSV by path; wasm replay now checks fresh points with signed-zero-sensitive equality.
