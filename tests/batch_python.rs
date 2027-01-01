//! Python batch packages use one validator source and retain their buffer contract.

#[test]
fn pure_python_batch_contracts() -> Result<(), Box<dyn core::error::Error>> {
    for args in [
        vec!["tools/gen_capi.py", "--check"],
        vec!["tools/matlab/gen_mex.py", "--check"],
        vec![
            "-m",
            "py_compile",
            "python/pyrmathrounding/_buffers.py",
            "python-pure/pyrmathrounding_pure/_buffers.py",
        ],
        vec![
            "-c",
            "import pathlib, sys; sys.path.insert(0, 'python-pure'); \
             from pyrmathrounding_pure._buffers import doubles; \
             assert pathlib.Path(doubles.__code__.co_filename).resolve() == \
             pathlib.Path('python/pyrmathrounding/_buffers.py').resolve()",
        ],
        vec!["python-pure/tests/test_pure.py"],
        vec!["python-pure/tests/test_batch.py"],
    ] {
        let output = std::process::Command::new("python3")
            .arg("-I")
            .args(&args)
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()?;
        assert!(
            output.status.success(),
            "{args:?}: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    Ok(())
}
