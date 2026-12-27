<?php

declare(strict_types=1);

namespace RiceMath\Rounding;

/**
 * Round decimal numbers with a rule you choose.
 * Each method has a double form and, except divideRounded, an F32 form for float values.
 */
final class Rounding
{
    private const INT32_MIN = -2147483648;
    private const INT32_MAX = 2147483647;
    private const UINT32_MAX = 4294967295;

    /** Round x to a count of decimal places. A negative count rounds to tens and so on. */
    public static function roundDecimals(float $x, int $decimals, Mode $mode, Reading $reading): float
    {
        self::range('decimals', $decimals, self::INT32_MIN, self::INT32_MAX);
        return self::scalar('rm_rounding_round_decimals', 'double', $x, $decimals, $mode, $reading);
    }

    /** Round x to a count of decimal places; x and the result are float values. */
    public static function roundDecimalsF32(float $x, int $decimals, Mode $mode, Reading $reading): float
    {
        self::range('decimals', $decimals, self::INT32_MIN, self::INT32_MAX);
        return self::scalar('rm_rounding_round_decimals_f32', 'float', $x, $decimals, $mode, $reading);
    }

    /** Round x to a count of significant figures. */
    public static function roundSignificant(float $x, int $figures, Mode $mode, Reading $reading): float
    {
        self::range('figures', $figures, 0, self::UINT32_MAX);
        return self::scalar('rm_rounding_round_significant', 'double', $x, $figures, $mode, $reading);
    }

    /** Round x to a count of significant figures; x and the result are float values. */
    public static function roundSignificantF32(float $x, int $figures, Mode $mode, Reading $reading): float
    {
        self::range('figures', $figures, 0, self::UINT32_MAX);
        return self::scalar('rm_rounding_round_significant_f32', 'float', $x, $figures, $mode, $reading);
    }

    /** Round x to the nearest multiple of step. The step must be greater than zero. */
    public static function roundToMultiple(float $x, float $step, Mode $mode, Reading $reading): float
    {
        return self::scalar('rm_rounding_round_to_multiple', 'double', $x, $step, $mode, $reading);
    }

    /** Round x to a multiple of step; all values are float values. */
    public static function roundToMultipleF32(float $x, float $step, Mode $mode, Reading $reading): float
    {
        return self::scalar('rm_rounding_round_to_multiple_f32', 'float', $x, $step, $mode, $reading);
    }

    /** Divide a by b and round the quotient to a whole number. */
    public static function divideRounded(int $a, int $b, Mode $mode): int
    {
        $ffi = Loader::ffi();
        $out = $ffi->new('int64_t');
        $detail = $ffi->new('rm_rounding_detail');
        $status = $ffi->rm_rounding_divide_rounded($a, $b, $mode->value, \FFI::addr($out), \FFI::addr($detail));
        self::check($status, $detail);
        return $out->cdata;
    }

    /** Write x as fixed decimal text with a count of places after the point. */
    public static function writeFixed(float $x, int $decimals, Mode $mode, Reading $reading): string
    {
        return self::text('rm_rounding_write_fixed', $x, $decimals, $mode, $reading);
    }

    /** Write x as fixed decimal text; x is a float value. */
    public static function writeFixedF32(float $x, int $decimals, Mode $mode, Reading $reading): string
    {
        return self::text('rm_rounding_write_fixed_f32', $x, $decimals, $mode, $reading);
    }

    /** Write x in scientific notation, such as 1.23e3. */
    public static function writeScientific(float $x, int $decimals, Mode $mode, Reading $reading): string
    {
        return self::text('rm_rounding_write_scientific', $x, $decimals, $mode, $reading);
    }

    /** Write x in scientific notation; x is a float value. */
    public static function writeScientificF32(float $x, int $decimals, Mode $mode, Reading $reading): string
    {
        return self::text('rm_rounding_write_scientific_f32', $x, $decimals, $mode, $reading);
    }

    private static function range(string $name, int $value, int $low, int $high): void
    {
        if ($value < $low || $value > $high) {
            throw new RoundingException(ErrorKind::Input, $name, 'out of range for the C type');
        }
    }

    private static function scalar(
        string $function,
        string $type,
        float $x,
        int|float $second,
        Mode $mode,
        Reading $reading,
    ): float {
        $ffi = Loader::ffi();
        $out = $ffi->new($type);
        $detail = $ffi->new('rm_rounding_detail');
        $status = $ffi->$function($x, $second, $mode->value, $reading->value, \FFI::addr($out), \FFI::addr($detail));
        self::check($status, $detail);
        return $out->cdata;
    }

    private static function text(string $function, float $x, int $decimals, Mode $mode, Reading $reading): string
    {
        self::range('decimals', $decimals, 0, self::UINT32_MAX);
        $ffi = Loader::ffi();
        $needed = $ffi->new('size_t');
        $detail = $ffi->new('rm_rounding_detail');
        $status = $ffi->$function(
            $x, $decimals, $mode->value, $reading->value, null, 0, \FFI::addr($needed), \FFI::addr($detail)
        );
        self::check($status, $detail);
        $size = $needed->cdata;
        $buffer = $ffi->new('uint8_t[' . max(1, $size) . ']');
        $status = $ffi->$function(
            $x, $decimals, $mode->value, $reading->value, $buffer, $size, \FFI::addr($needed), \FFI::addr($detail)
        );
        self::check($status, $detail);
        return \FFI::string($buffer, $size);
    }

    private static function check(int $status, \FFI\CData $detail): void
    {
        if ($status === 0) {
            return;
        }
        $kind = ErrorKind::tryFrom($detail->kind) ?? ErrorKind::Internal;
        throw new RoundingException($kind, self::field($detail->argument, 32), self::field($detail->reason, 80));
    }

    private static function field(\FFI\CData $bytes, int $size): string
    {
        $text = \FFI::string($bytes, $size);
        $end = strpos($text, "\0");
        return $end === false ? $text : substr($text, 0, $end);
    }
}
