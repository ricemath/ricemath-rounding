<?php

declare(strict_types=1);

namespace RiceMath\Rounding;

/** Find and load the C library. */
final class Loader
{
    private static ?\FFI $ffi = null;

    /** Return the FFI object. Load the library on the first call. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load();
    }

    /** Return the file name of the library for this operating system. */
    public static function libraryName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Windows' => 'ricemath_rounding_capi.dll',
            'Darwin' => 'libricemath_rounding_capi.dylib',
            default => 'libricemath_rounding_capi.so',
        };
    }

    /**
     * Return the places to try, in order. A place is a file path or a bare name.
     *
     * @return list<string>
     */
    public static function candidates(): array
    {
        $found = [];
        $named = getenv('RICEMATH_ROUNDING_LIB');
        if (is_string($named) && $named !== '') {
            $found[] = $named;
        }
        $found[] = dirname(__DIR__) . DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR
            . self::libraryName();
        $found[] = self::libraryName();
        return $found;
    }

    private static function load(): \FFI
    {
        if (!extension_loaded('ffi')) {
            throw new RoundingException(
                ErrorKind::Internal,
                'ffi',
                'the PHP extension ffi is not loaded; set ffi.enable to 1 or preload'
            );
        }
        $header = file_get_contents(__DIR__ . DIRECTORY_SEPARATOR . 'declarations.h');
        if ($header === false) {
            throw new RoundingException(ErrorKind::Internal, 'declarations.h', 'cannot read the file');
        }
        $tried = [];
        foreach (self::candidates() as $place) {
            $bare = !str_contains($place, DIRECTORY_SEPARATOR);
            if (!$bare && !is_file($place)) {
                $tried[] = $place . ' (no such file)';
                continue;
            }
            try {
                return \FFI::cdef($header, $place);
            } catch (\FFI\Exception $error) {
                $tried[] = $place . ' (' . $error->getMessage() . ')';
            }
        }
        throw new RoundingException(
            ErrorKind::Internal,
            'RICEMATH_ROUNDING_LIB',
            'the C library did not load; tried: ' . implode('; ', $tried)
        );
    }
}
