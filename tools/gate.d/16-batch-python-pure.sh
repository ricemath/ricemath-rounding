step "pure Python batch buffers: scalar bits, errors, lengths, and overlapping views"
python3 -I tools/python/gen_buffers.py --check
python3 -I python-pure/tests/test_batch.py
