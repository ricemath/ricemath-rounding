//! Batch results are defined by the scalar calls.
use ricemath_rounding::{
    BatchError, Error, Mode, Reading, round_decimals, round_decimals_batch, round_significant,
    round_significant_batch, round_to_multiple, round_to_multiple_batch,
};

#[test]
fn scalar_bits_at_all_lengths() -> Result<(), BatchError> {
    for len in [0, 1, 63, 64, 65, 200] {
        let values: Vec<_> = (0..len).map(|i| f64::from(i) / 8.0 - 12.5).collect();
        let n = values.len();
        let modes: Vec<_> = [
            Mode::HalfEven,
            Mode::HalfUp,
            Mode::HalfDown,
            Mode::Up,
            Mode::Down,
            Mode::Ceiling,
            Mode::Floor,
        ]
        .into_iter()
        .cycle()
        .take(n)
        .collect();
        for reading in [Reading::Exact, Reading::Shortest] {
            let readings = vec![reading; n];
            let mut out = vec![0.0; n];
            round_decimals_batch(&values, &vec![1; n], &modes, &readings, &mut out)?;
            for ((&x, &actual), &mode) in values.iter().zip(&out).zip(&modes) {
                assert_eq!(
                    Ok(actual.to_bits()),
                    round_decimals(x, 1, mode, reading).map(f64::to_bits)
                );
            }
            round_significant_batch(&values, &vec![2; n], &modes, &readings, &mut out)?;
            for ((&x, &actual), &mode) in values.iter().zip(&out).zip(&modes) {
                assert_eq!(
                    Ok(actual.to_bits()),
                    round_significant(x, 2, mode, reading).map(f64::to_bits)
                );
            }
            round_to_multiple_batch(&values, &vec![0.25; n], &modes, &readings, &mut out)?;
            for ((&x, &actual), &mode) in values.iter().zip(&out).zip(&modes) {
                assert_eq!(
                    Ok(actual.to_bits()),
                    round_to_multiple(x, 0.25, mode, reading).map(f64::to_bits)
                );
            }
        }
    }
    Ok(())
}

#[test]
fn isolated_errors_and_first_index() {
    let modes = [Mode::HalfEven; 4];
    let readings = [Reading::Exact; 4];
    for bad in [f64::NAN, f64::INFINITY] {
        let values = [1.25, bad, -0.0, 2.5];
        let mut out = [0.0; 4];
        for kind in 0..3 {
            let result = match kind {
                0 => round_decimals_batch(&values, &[1; 4], &modes, &readings, &mut out),
                1 => round_significant_batch(&values, &[2; 4], &modes, &readings, &mut out),
                _ => round_to_multiple_batch(&values, &[0.5; 4], &modes, &readings, &mut out),
            };
            assert_eq!(
                result,
                Err(BatchError {
                    index: Some(1),
                    error: Error::InvalidInput {
                        name: "x",
                        reason: "must be finite"
                    }
                })
            );
            assert_eq!(out.get(1).map(|x| x.to_bits()), Some(f64::NAN.to_bits()));
            assert_eq!(out.get(2).map(|x| x.to_bits()), Some((-0.0_f64).to_bits()));
            assert_eq!(out.get(3).copied(), Some(2.5));
        }
    }
    let mut out = [0.0; 4];
    let x = [1.25; 4];
    for (result, scalar) in [
        (
            round_decimals_batch(&x, &[1, 1101, 1, 1], &modes, &readings, &mut out),
            round_decimals(1.25, 1101, Mode::HalfEven, Reading::Exact),
        ),
        (
            round_significant_batch(&x, &[2, 0, 2, 2], &modes, &readings, &mut out),
            round_significant(1.25, 0, Mode::HalfEven, Reading::Exact),
        ),
        (
            round_to_multiple_batch(&x, &[0.5, 0.0, 0.5, 0.5], &modes, &readings, &mut out),
            round_to_multiple(1.25, 0.0, Mode::HalfEven, Reading::Exact),
        ),
    ] {
        assert_eq!(
            result.map_err(|e| (e.index, e.error)),
            scalar.map(|_| ()).map_err(|e| (Some(1), e))
        );
    }
    assert!(out.get(1).is_some_and(|v| v.is_nan()));
    assert!(out.get(3).is_some_and(|v| v.is_finite()));
    let first = round_decimals_batch(
        &[1.0, f64::NAN, 2.0, f64::INFINITY],
        &[1; 4],
        &modes,
        &readings,
        &mut out,
    );
    assert_eq!(first.map_err(|e| e.index), Err(Some(1)));
    assert!(out.get(1).is_some_and(|v| v.is_nan()));
    assert!(out.get(3).is_some_and(|v| v.is_nan()));
}

#[test]
fn each_length_error_leaves_output_unchanged() {
    let x = [1.25; 2];
    let modes = [Mode::HalfEven; 3];
    let readings = [Reading::Exact; 3];
    for (mismatch, found) in (0..4).flat_map(|i| [1, 3].map(|n| (i, n))) {
        let mut out = [42.0; 3];
        let count = |at| if mismatch == at { found } else { 2 };
        let check = |result: Result<(), BatchError>, name| {
            assert_eq!(
                result,
                Err(BatchError {
                    index: None,
                    error: Error::Length {
                        name,
                        expected: 2,
                        found
                    }
                })
            );
        };
        check(
            round_decimals_batch(
                &x,
                &vec![1; count(0)],
                modes.get(..count(1)).unwrap_or(&[]),
                readings.get(..count(2)).unwrap_or(&[]),
                out.get_mut(..count(3)).unwrap_or(&mut []),
            ),
            ["decimals", "mode", "reading", "out"]
                .get(mismatch)
                .copied()
                .unwrap_or(""),
        );
        check(
            round_significant_batch(
                &x,
                &vec![2; count(0)],
                modes.get(..count(1)).unwrap_or(&[]),
                readings.get(..count(2)).unwrap_or(&[]),
                out.get_mut(..count(3)).unwrap_or(&mut []),
            ),
            ["figures", "mode", "reading", "out"]
                .get(mismatch)
                .copied()
                .unwrap_or(""),
        );
        check(
            round_to_multiple_batch(
                &x,
                &vec![0.5; count(0)],
                modes.get(..count(1)).unwrap_or(&[]),
                readings.get(..count(2)).unwrap_or(&[]),
                out.get_mut(..count(3)).unwrap_or(&mut []),
            ),
            ["step", "mode", "reading", "out"]
                .get(mismatch)
                .copied()
                .unwrap_or(""),
        );
        assert_eq!(out.map(f64::to_bits), [42.0_f64.to_bits(); 3]);
    }
}

#[test]
fn overflow_is_the_scalar_error_and_later_rows_are_written() {
    let modes = [Mode::Up; 2];
    let readings = [Reading::Exact; 2];
    let mut out = [42.0; 2];
    let scalar = round_significant(f64::MAX, 1, Mode::Up, Reading::Exact);
    assert!(scalar.is_err());
    let result = round_significant_batch(&[f64::MAX, -0.0], &[1; 2], &modes, &readings, &mut out);
    assert_eq!(
        result.map_err(|e| (e.index, e.error)),
        scalar.map(|_| ()).map_err(|e| (Some(0), e))
    );
    assert_eq!(out.first().map(|x| x.to_bits()), Some(f64::NAN.to_bits()));
    assert_eq!(out.get(1).map(|x| x.to_bits()), Some((-0.0_f64).to_bits()));
}

#[test]
fn benchmark_page_has_a_reason_for_each_selected_function() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/benchmarks.md").is_file() {
        return;
    }
    let text = std::fs::read_to_string(root.join("docs/benchmarks.md"));
    assert!(text.is_ok());
    let text = text.unwrap_or_default();
    for name in ["round_decimals", "round_significant", "round_to_multiple"] {
        let prefix = format!("| `{name}` | `{name}_batch` | No | ");
        assert!(
            text.lines()
                .any(|line| line.starts_with(&prefix) && line.len() > prefix.len() + 10)
        );
    }
    assert!(text.contains("This run measured no speed."));
}
