//! Compute the native Blood replay table. This example reads no files.
//!
//! Columns are name, input bits, precision, mode, reading, writer kind, result.
//! Error rows use the same columns for the variant and its fields. A final
//! computed count makes a removed row detectable. No expected output is stored.

use core::fmt;
use std::collections::BTreeSet;
use std::io::{self, Write};

use ricemath_rounding::{
    Error, Float, Mode, Reading, divide_rounded, round_decimals, round_significant,
    round_to_multiple, write_fixed, write_scientific,
};

type Failure = Box<dyn core::error::Error>;

trait Bits: Float {
    const SUFFIX: &'static str;
    fn encoded(self) -> String;
}
impl Bits for f64 {
    const SUFFIX: &'static str = "";
    fn encoded(self) -> String {
        format!("{:016x}", self.to_bits())
    }
}
impl Bits for f32 {
    const SUFFIX: &'static str = "_f32";
    fn encoded(self) -> String {
        format!("{:08x}", self.to_bits())
    }
}

struct Failing;
impl fmt::Write for Failing {
    fn write_str(&mut self, _: &str) -> fmt::Result {
        Err(fmt::Error)
    }
}

fn error_name(error: Error) -> String {
    match error {
        Error::InvalidInput { .. } => "InvalidInput".into(),
        Error::Length { .. } => "Length".into(),
        Error::Overflow { .. } => "Overflow".into(),
        Error::Write => "Write".into(),
        other => other.to_string(),
    }
}

#[derive(Default)]
struct Table {
    keys: BTreeSet<String>,
    checksum: u64,
}
impl Table {
    fn row(&mut self, out: &mut impl Write, key: &str, result: &str) -> io::Result<()> {
        if self.keys.insert(key.to_owned()) {
            let line = format!("{key}\t{result}\n");
            for byte in line.bytes() {
                self.checksum = (self.checksum * 257 + u64::from(byte)) % 1_000_000_007;
            }
            out.write_all(line.as_bytes())?;
        }
        Ok(())
    }

    fn multiple<T: Bits>(
        &mut self,
        out: &mut impl Write,
        x: T,
        step: T,
        mode: Mode,
        reading: Reading,
    ) -> Result<(), Failure> {
        let mode_number = MODES.iter().position(|m| *m == mode).ok_or("mode")?;
        let key = format!(
            "round_to_multiple{}\t{}\t{}\t{mode_number}\t{}\t0",
            T::SUFFIX,
            x.encoded(),
            step.encoded(),
            u8::from(reading == Reading::Shortest)
        );
        let result = round_to_multiple(x, step, mode, reading)
            .map(Bits::encoded)
            .unwrap_or_else(error_name);
        self.row(out, &key, &result)?;
        Ok(())
    }

    fn division(
        &mut self,
        out: &mut impl Write,
        a: i64,
        b: i64,
        mode: Mode,
    ) -> Result<(), Failure> {
        let mode_number = MODES.iter().position(|m| *m == mode).ok_or("mode")?;
        let key = format!("divide_rounded\t{a}\t{b}\t{mode_number}\t0\t0");
        let result = divide_rounded(a, b, mode)
            .map(|v| v.to_string())
            .unwrap_or_else(error_name);
        self.row(out, &key, &result)?;
        Ok(())
    }

    fn case<T: Bits>(
        &mut self,
        out: &mut impl Write,
        function: &str,
        x: T,
        precision: i64,
        mode: Mode,
        reading: Reading,
    ) -> Result<(), Failure> {
        let name = format!("{function}{}", T::SUFFIX);
        let mode_number = match mode {
            Mode::HalfEven => 0,
            Mode::HalfUp => 1,
            Mode::HalfDown => 2,
            Mode::Up => 3,
            Mode::Down => 4,
            Mode::Ceiling => 5,
            Mode::Floor => 6,
            _ => return Err("unsupported mode".into()),
        };
        let reading_number = u8::from(reading == Reading::Shortest);
        let key = format!(
            "{name}\t{}\t{precision}\t{mode_number}\t{reading_number}",
            x.encoded()
        );
        let result = match function {
            "round_decimals" => {
                round_decimals(x, i32::try_from(precision)?, mode, reading).map(Bits::encoded)
            }
            "round_significant" => {
                round_significant(x, u32::try_from(precision)?, mode, reading).map(Bits::encoded)
            }
            _ => {
                let mut text = String::new();
                let result = if function == "write_fixed" {
                    write_fixed(x, u32::try_from(precision)?, mode, reading, &mut text)
                } else {
                    write_scientific(x, u32::try_from(precision)?, mode, reading, &mut text)
                };
                result.map(|()| text)
            }
        };
        self.row(
            out,
            &format!("{key}\t0"),
            &result.unwrap_or_else(error_name),
        )?;
        if function.starts_with("write_") {
            let result = if function == "write_fixed" {
                write_fixed(x, u32::try_from(precision)?, mode, reading, &mut Failing)
            } else {
                write_scientific(x, u32::try_from(precision)?, mode, reading, &mut Failing)
            };
            self.row(
                out,
                &format!("{key}\t1"),
                &result.map_or_else(error_name, |()| String::new()),
            )?;
        }
        Ok(())
    }
}

const MODES: [Mode; 7] = [
    Mode::HalfEven,
    Mode::HalfUp,
    Mode::HalfDown,
    Mode::Up,
    Mode::Down,
    Mode::Ceiling,
    Mode::Floor,
];

fn cases<T: Bits>(table: &mut Table, out: &mut impl Write) -> Result<(), Failure> {
    // The input sets below come from values.tsv and tests/{decimals,figures,format}.rs.
    // The Cartesian products include every fixture input; extra combinations test edges.
    for (function, inputs, precisions) in INPUTS {
        for text in *inputs {
            let x = T::parse(text).ok_or("invalid source input")?;
            for precision in *precisions {
                for mode in MODES {
                    for reading in [Reading::Exact, Reading::Shortest] {
                        table.case(out, function, x, *precision, mode, reading)?;
                    }
                }
            }
        }
    }
    Ok(())
}

fn multiple_cases<T: Bits>(table: &mut Table, out: &mut impl Write) -> Result<(), Failure> {
    for (a, b) in [
        ("-0.3", "0.05"),
        ("-0.3", "0.25"),
        ("-0.3", "0.5"),
        ("-0.3", "3.0"),
        ("-0.3", "5.0"),
        ("-0.7", "0.05"),
        ("-0.7", "0.25"),
        ("-0.7", "0.5"),
        ("-0.7", "3.0"),
        ("-0.7", "5.0"),
        ("-1.25", "0.05"),
        ("-1.25", "0.25"),
        ("-1.25", "0.5"),
        ("-1.25", "3.0"),
        ("-1.25", "5.0"),
        ("-10.0", "0.05"),
        ("-10.0", "0.25"),
        ("-10.0", "0.5"),
        ("-10.0", "3.0"),
        ("-10.0", "5.0"),
        ("-123.456", "0.05"),
        ("-123.456", "0.25"),
        ("-123.456", "0.5"),
        ("-123.456", "3.0"),
        ("-123.456", "5.0"),
        ("-2.5", "0.05"),
        ("-2.5", "0.25"),
        ("-2.5", "0.5"),
        ("-2.5", "3.0"),
        ("-2.5", "5.0"),
        ("-7.5", "0.05"),
        ("-7.5", "0.25"),
        ("-7.5", "0.5"),
        ("-7.5", "3.0"),
        ("-7.5", "5.0"),
        ("0.3", "0.05"),
        ("0.3", "0.25"),
        ("0.3", "0.5"),
        ("0.3", "3.0"),
        ("0.3", "5.0"),
        ("0.7", "0.05"),
        ("0.7", "0.25"),
        ("0.7", "0.5"),
        ("0.7", "3.0"),
        ("0.7", "5.0"),
        ("1.25", "0.05"),
        ("1.25", "0.25"),
        ("1.25", "0.5"),
        ("1.25", "3.0"),
        ("1.25", "5.0"),
        ("10.0", "0.05"),
        ("10.0", "0.25"),
        ("10.0", "0.5"),
        ("10.0", "3.0"),
        ("10.0", "5.0"),
        ("123.456", "0.05"),
        ("123.456", "0.25"),
        ("123.456", "0.5"),
        ("123.456", "3.0"),
        ("123.456", "5.0"),
        ("2.5", "0.05"),
        ("2.5", "0.25"),
        ("2.5", "0.5"),
        ("2.5", "3.0"),
        ("2.5", "5.0"),
        ("7.5", "0.05"),
        ("7.5", "0.25"),
        ("7.5", "0.5"),
        ("7.5", "3.0"),
        ("7.5", "5.0"),
        ("0.3", "0.1"),
        ("0.7", "0.1"),
        ("7.5", "0.5"),
        ("-2.5", "0.05"),
        ("1.5", "0.5"),
        ("0.0", "0.5"),
        ("-0.0", "0.5"),
        ("-0.3", "5.0"),
        ("1.7976931348623157e308", "1e308"),
        ("1.7976931348623157e308", "1.7976931348623157e308"),
        ("5e-324", "5e-324"),
        ("1.7976931348623157e308", "5e-324"),
        ("5e-324", "1.7976931348623157e308"),
        ("3.4028234663852886e38", "3e38"),
        ("3.4028234663852886e38", "3.4028234663852886e38"),
        ("1.401298464324817e-45", "1.401298464324817e-45"),
        ("3.4028234663852886e38", "1.401298464324817e-45"),
        ("1.401298464324817e-45", "3.4028234663852886e38"),
        ("NaN", "0.0"),
        ("inf", "0.0"),
        ("-inf", "0.0"),
        ("1.0", "0.0"),
        ("1.0", "-0.0"),
        ("1.0", "-1.0"),
        ("1.0", "NaN"),
        ("1.0", "inf"),
        ("1.0", "-inf"),
    ] {
        for mode in MODES {
            for reading in [Reading::Exact, Reading::Shortest] {
                table.multiple(
                    out,
                    T::parse(a).ok_or("x")?,
                    T::parse(b).ok_or("step")?,
                    mode,
                    reading,
                )?;
            }
        }
    }
    Ok(())
}

fn emit(out: &mut impl Write) -> Result<usize, Failure> {
    let mut table = Table::default();
    cases::<f64>(&mut table, out)?;
    cases::<f32>(&mut table, out)?;
    multiple_cases::<f64>(&mut table, out)?;
    multiple_cases::<f32>(&mut table, out)?;
    for (a, b) in [
        (-1, 1),
        (-1, 10),
        (-1, 2),
        (-1, 3),
        (-1, 7),
        (-100, 1),
        (-100, 10),
        (-100, 2),
        (-100, 3),
        (-100, 7),
        (-15, 1),
        (-15, 10),
        (-15, 2),
        (-15, 3),
        (-15, 7),
        (-25, 1),
        (-25, 10),
        (-25, 2),
        (-25, 3),
        (-25, 7),
        (-5, 1),
        (-5, 10),
        (-5, 2),
        (-5, 3),
        (-5, 7),
        (-7, 1),
        (-7, 10),
        (-7, 2),
        (-7, 3),
        (-7, 7),
        (-9007199254740993, 1),
        (-9007199254740993, 10),
        (-9007199254740993, 2),
        (-9007199254740993, 3),
        (-9007199254740993, 7),
        (-9223372036854775807, 1),
        (-9223372036854775807, 10),
        (-9223372036854775807, 2),
        (-9223372036854775807, 3),
        (-9223372036854775807, 7),
        (0, -1),
        (0, -10),
        (0, -2),
        (0, -3),
        (0, -7),
        (0, 1),
        (0, 10),
        (0, 2),
        (0, 3),
        (0, 7),
        (1, -1),
        (1, -10),
        (1, -2),
        (1, -3),
        (1, -7),
        (1, 1),
        (1, 10),
        (1, 2),
        (1, 3),
        (1, 7),
        (100, -1),
        (100, -10),
        (100, -2),
        (100, -3),
        (100, -7),
        (100, 1),
        (100, 10),
        (100, 2),
        (100, 3),
        (100, 7),
        (15, -1),
        (15, -10),
        (15, -2),
        (15, -3),
        (15, -7),
        (15, 1),
        (15, 10),
        (15, 2),
        (15, 3),
        (15, 7),
        (25, -1),
        (25, -10),
        (25, -2),
        (25, -3),
        (25, -7),
        (25, 1),
        (25, 10),
        (25, 2),
        (25, 3),
        (25, 7),
        (5, -1),
        (5, -10),
        (5, -2),
        (5, -3),
        (5, -7),
        (5, 1),
        (5, 10),
        (5, 2),
        (5, 3),
        (5, 7),
        (7, -1),
        (7, -10),
        (7, -2),
        (7, -3),
        (7, -7),
        (7, 1),
        (7, 10),
        (7, 2),
        (7, 3),
        (7, 7),
        (9007199254740993, -1),
        (9007199254740993, -10),
        (9007199254740993, -2),
        (9007199254740993, -3),
        (9007199254740993, -7),
        (9007199254740993, 1),
        (9007199254740993, 10),
        (9007199254740993, 2),
        (9007199254740993, 3),
        (9007199254740993, 7),
        (9223372036854775807, -1),
        (9223372036854775807, -10),
        (9223372036854775807, -2),
        (9223372036854775807, -3),
        (9223372036854775807, -7),
        (9223372036854775807, 1),
        (9223372036854775807, 10),
        (9223372036854775807, 2),
        (9223372036854775807, 3),
        (9223372036854775807, 7),
        (5, 0),
        (0, 0),
        (0, 1),
        (7, 2),
        (-25, 3),
        (15, -2),
        (i64::MIN, 1),
        (i64::MIN, -1),
        (i64::MIN, i64::MIN),
        (i64::MAX, i64::MIN),
        (i64::MAX, 1),
        (1, i64::MIN),
        (-1, i64::MIN),
    ] {
        for mode in MODES {
            table.division(out, a, b, mode)?;
        }
    }
    for (key, error) in [
        (
            "InvalidInput\tx\tmust be finite\t0\t0",
            Error::InvalidInput {
                name: "x",
                reason: "must be finite",
            },
        ),
        (
            "Length\tout\t3,1\t0\t0",
            Error::Length {
                name: "out",
                expected: 3,
                found: 1,
            },
        ),
        (
            "Overflow\tround_decimals\t-\t0\t0",
            Error::Overflow {
                function: "round_decimals",
            },
        ),
        ("Write\t-\t-\t0\t0", Error::Write),
    ] {
        table.row(out, &format!("Error\t{key}"), &error.to_string())?;
    }
    let count = table.keys.len();
    writeln!(out, "table\t{count}\t{}", table.checksum)?;
    Ok(count)
}

fn main() -> Result<(), Failure> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    emit(&mut out)?;
    out.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_reference_encoding_and_coverage() -> Result<(), Failure> {
        let mut output = Vec::new();
        let count = emit(&mut output)?;
        let text = String::from_utf8(output)?;
        assert_eq!(text.lines().count(), count + 1);
        assert!(
            text.lines()
                .last()
                .ok_or("trailer")?
                .starts_with(&format!("table\t{count}\t"))
        );
        for name in [
            "round_decimals",
            "round_significant",
            "round_to_multiple",
            "write_fixed",
            "write_scientific",
        ] {
            for suffix in ["", "_f32"] {
                let prefix = format!("{name}{suffix}\t");
                let rows: Vec<_> = text
                    .lines()
                    .filter(|line| line.starts_with(&prefix))
                    .collect();
                assert!(rows.len() >= 3);
                for row in rows {
                    let fields: Vec<_> = row.split('\t').collect();
                    assert_eq!(fields.len(), 7);
                    let bits = fields.get(1).ok_or("input bits")?;
                    assert_eq!(bits.len(), if suffix.is_empty() { 16 } else { 8 });
                    assert!(u64::from_str_radix(bits, 16).is_ok());
                }
            }
        }
        assert_eq!(
            text.lines()
                .filter(|row| row.starts_with("Error\t"))
                .count(),
            4
        );
        Ok(())
    }
}

const INPUTS: &[(&str, &[&str], &[i64])] = &[
    (
        "round_decimals",
        &[
            "-0.0",
            "-0.045",
            "-0.1",
            "-0.125",
            "-0.3",
            "-0.5",
            "-1.005",
            "-1.5",
            "-1.7976931348623157e+308",
            "-1000000000000000.5",
            "-123456.789",
            "-1250.0",
            "-1350.0",
            "-1e+22",
            "-1e-07",
            "-2.5",
            "-2.675",
            "-4.35",
            "-49.0",
            "-5e-324",
            "-9.99",
            "-9.995",
            "-99.5",
            "-inf",
            "0.0",
            "0.045",
            "0.04500000178813934",
            "0.0999",
            "0.1",
            "0.10000000149011612",
            "0.125",
            "0.3",
            "0.5",
            "1.0",
            "1.2",
            "1.25",
            "1.0049999952316284",
            "1.005",
            "1.1754943508222875e-38",
            "1.401298464324817e-45",
            "1.5",
            "1.7976931348623157e+308",
            "1000000000000000.5",
            "123456.789",
            "1250.0",
            "1350.0",
            "16777216.0",
            "1e+22",
            "1e-07",
            "1e-5",
            "1e21",
            "2.2250738585072014e-308",
            "2.5",
            "2.674999952316284",
            "2.675",
            "3.4028234663852886e38",
            "4.35",
            "49.0",
            "5e-324",
            "9.99",
            "9.995",
            "99.5",
            "NaN",
            "inf",
        ],
        &[
            -2_147_483_648,
            -1101,
            -1100,
            -309,
            -3,
            -2,
            -1,
            0,
            1,
            2,
            3,
            8,
            324,
            1100,
            1101,
            2_147_483_647,
        ],
    ),
    (
        "round_significant",
        &[
            "-0.0",
            "-0.045",
            "-0.1",
            "-0.125",
            "-0.3",
            "-0.5",
            "-1.005",
            "-1.5",
            "-1.7976931348623157e+308",
            "-1000000000000000.5",
            "-123456.789",
            "-1250.0",
            "-1350.0",
            "-1e+22",
            "-1e-07",
            "-2.5",
            "-2.675",
            "-4.35",
            "-49.0",
            "-5e-324",
            "-9.99",
            "-9.995",
            "-99.5",
            "-inf",
            "0.0",
            "0.045",
            "0.0999",
            "0.1",
            "0.125",
            "0.3",
            "0.5",
            "1.0",
            "1.2",
            "1.25",
            "1.005",
            "1.1754943508222875e-38",
            "1.401298464324817e-45",
            "1.5",
            "1.7976931348623157e+308",
            "1000000000000000.5",
            "123456.789",
            "1250.0",
            "1350.0",
            "1e+22",
            "1e-07",
            "1e-5",
            "1e21",
            "2.2250738585072014e-308",
            "2.5",
            "2.675",
            "3.4028234663852886e38",
            "4.35",
            "49.0",
            "5e-324",
            "9.99",
            "9.995",
            "99.5",
            "NaN",
            "inf",
        ],
        &[
            0,
            1,
            2,
            3,
            6,
            7,
            15,
            17,
            309,
            1000,
            1074,
            1100,
            1400,
            4_294_967_295,
        ],
    ),
    (
        "write_fixed",
        &[
            "-0.0",
            "-0.004",
            "-2.675",
            "-9.99",
            "-inf",
            "0.0",
            "0.045",
            "0.0999",
            "0.1",
            "0.125",
            "0.3",
            "0.5",
            "1.0",
            "1.2",
            "1.25",
            "1.005",
            "1.1754943508222875e-38",
            "1.401298464324817e-45",
            "1.5",
            "1.7976931348623157e+308",
            "1000000000000000.5",
            "123456.789",
            "1250.0",
            "1350.0",
            "1e+22",
            "1e-07",
            "1e-5",
            "1e21",
            "2.2250738585072014e-308",
            "2.5",
            "2.675",
            "3.4028234663852886e38",
            "4.35",
            "49.0",
            "5e-324",
            "9.99",
            "9.995",
            "99.5",
            "NaN",
            "inf",
        ],
        &[0, 1, 2, 3, 5, 17, 1100, 1101, 4_294_967_295],
    ),
    (
        "write_scientific",
        &[
            "-0.0",
            "-0.004",
            "-2.675",
            "-9.99",
            "-inf",
            "0.0",
            "0.045",
            "0.0999",
            "0.1",
            "0.125",
            "0.3",
            "0.5",
            "1.0",
            "1.2",
            "1.25",
            "1.005",
            "1.1754943508222875e-38",
            "1.401298464324817e-45",
            "1.5",
            "1.7976931348623157e+308",
            "1000000000000000.5",
            "123456.789",
            "1250.0",
            "1350.0",
            "1e+22",
            "1e-07",
            "1e-5",
            "1e21",
            "2.2250738585072014e-308",
            "2.5",
            "2.675",
            "3.4028234663852886e38",
            "4.35",
            "49.0",
            "5e-324",
            "9.99",
            "9.995",
            "99.5",
            "NaN",
            "inf",
        ],
        &[0, 1, 2, 3, 5, 17, 1100, 1101, 4_294_967_295],
    ),
];
