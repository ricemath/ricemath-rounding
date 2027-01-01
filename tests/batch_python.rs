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

#[test]
fn pure_buffer_source_survives_source_archive_and_wheel() -> Result<(), Box<dyn core::error::Error>>
{
    let script = r#"
import pathlib, shutil, subprocess, sys, tarfile, tempfile, zipfile
root = pathlib.Path.cwd()
with tempfile.TemporaryDirectory() as work:
    work = pathlib.Path(work)
    source = work / 'tree/python-pure'
    shutil.copytree(root / 'python-pure', source,
                    ignore=shutil.ignore_patterns('build', 'dist', '*.egg-info', '__pycache__'))
    canonical = source.parent / 'python/pyrmathrounding/_buffers.py'
    canonical.parent.mkdir(parents=True)
    shutil.copyfile(root / 'python/pyrmathrounding/_buffers.py', canonical)
    archives = work / 'archives'
    archives.mkdir()
    subprocess.run([sys.executable, '-I', '-c',
        f'from setuptools.build_meta import build_sdist; build_sdist({str(archives)!r})'],
        cwd=source, check=True, timeout=15)
    extracted = work / 'extracted'
    with tarfile.open(next(archives.glob('*.tar.gz'))) as archive:
        archive.extractall(extracted, filter='data')
    wheel_dir = work / 'wheels'
    wheel_dir.mkdir()
    subprocess.run([sys.executable, '-I', '-c',
        f'from setuptools.build_meta import build_wheel; build_wheel({str(wheel_dir)!r})'],
        cwd=next(extracted.iterdir()), check=True, timeout=15)
    installed = work / 'installed'
    with zipfile.ZipFile(next(wheel_dir.glob('*.whl'))) as wheel:
        assert wheel.read('pyrmathrounding_pure/_buffer_source.py') == canonical.read_bytes()
        wheel.extractall(installed)
    subprocess.run([sys.executable, '-I', '-c',
        f'import sys; sys.path.insert(0, {str(installed)!r}); '
        'from array import array; import pyrmathrounding_pure as r; '
        'x = array("d", [1.25, -0.0]); out = array("d", [42., 42.]); '
        'r.round_decimals_batch(x, [1, 0], ["half_even"] * 2, ["exact"] * 2, out); '
        'assert out.tobytes() == array("d", [1.2, -0.0]).tobytes()'],
        cwd=installed, check=True, timeout=10)
"#;
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()?;
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}
