<?php

declare(strict_types=1);

namespace RiceMath\Pauli;

/** The loader of the C library and the memory helpers. Internal. */
final class Native
{
    private static ?\FFI $ffi = null;

    /** @var list<Box> boxes that a call may still read; the next call frees them */
    private static array $live = [];

    /** Return the FFI object of the C library; load it at the first call. */
    public static function ffi(): \FFI
    {
        if (self::$ffi === null) {
            self::$ffi = self::load();
        }
        return self::$ffi;
    }

    /** Return the file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_pauli_capi.dylib',
            'Windows' => 'ricemath_pauli_capi.dll',
            default => 'libricemath_pauli_capi.so',
        };
    }

    private static function load(): \FFI
    {
        $decl = file_get_contents(__DIR__ . '/declarations.h');
        $name = self::fileName();
        $tried = [];
        $env = getenv('RICEMATH_PAULI_LIB');
        $candidates = [];
        if ($env !== false && $env !== '') {
            $candidates[] = ['RICEMATH_PAULI_LIB', $env, true];
        }
        $candidates[] = ['php/lib', dirname(__DIR__) . '/lib/' . $name, true];
        $candidates[] = ['system search', $name, false];
        foreach ($candidates as [$label, $path, $isFile]) {
            if ($isFile && !is_file($path)) {
                $tried[] = "$label: $path (no such file)";
                continue;
            }
            try {
                return \FFI::cdef((string) $decl, $path);
            } catch (\FFI\Exception $e) {
                $tried[] = "$label: $path (" . $e->getMessage() . ')';
            }
        }
        $message = 'The C library ' . $name . ' did not load. Tried: ' . implode('; ', $tried)
            . '. Set RICEMATH_PAULI_LIB to the file, or put it in the php/lib folder.';
        throw new PauliException($message, ErrorKind::LibraryNotFound);
    }

    /** Return the number of 64-bit words for n bits. */
    public static function words(int $n): int
    {
        return intdiv($n + 63, 64);
    }

    /** Make a C array of uint64_t with room for $cap values and fill it. */
    public static function u64(array $values, int $cap): \FFI\CData
    {
        $cap = max(1, $cap, count($values));
        $a = self::ffi()->new("uint64_t[$cap]");
        foreach (array_values($values) as $i => $v) {
            $a[$i] = $v;
        }
        return $a;
    }

    /** Read $count values from a C array. */
    public static function readU64(\FFI\CData $a, int $count): array
    {
        $out = [];
        for ($i = 0; $i < $count; $i++) {
            $out[] = (int) $a[$i];
        }
        return $out;
    }

    /** Make a C Pauli string with storage for $cap words. */
    public static function str(PauliString $p, int $cap = 0): Box
    {
        $cap = max($cap, self::words($p->n));
        $x = self::u64($p->x, $cap);
        $z = self::u64($p->z, $cap);
        $s = self::ffi()->new('rm_pauli_string');
        $s->n = $p->n;
        $s->x = self::ffi()->cast('uint64_t *', $x);
        $s->z = self::ffi()->cast('uint64_t *', $z);
        $s->phase = $p->phase;
        return self::$live[] = new Box($s, [$x, $z]);
    }

    /** Make an empty C Pauli string for n qubits with storage for $cap words. */
    public static function strEmpty(int $n, int $cap = 0): Box
    {
        return self::str(new PauliString($n, [], [], 0), $cap);
    }

    /** Read a C Pauli string. */
    public static function readStr(Box $b): PauliString
    {
        $n = (int) $b->obj->n;
        $w = self::words($n);
        return new PauliString($n, self::readU64($b->keep[0], $w), self::readU64($b->keep[1], $w), (int) $b->obj->phase);
    }

    /** Make a C tableau; the lengths of the storage are $bitsLen and $signsLen words. */
    public static function tab(Tableau $t, ?int $bitsLen = null, ?int $signsLen = null): Box
    {
        $w = self::words($t->n);
        $bitsLen ??= 4 * $t->n * $w;
        $signsLen ??= self::words(2 * $t->n);
        $bits = self::u64($t->bits, $bitsLen);
        $signs = self::u64($t->signs, $signsLen);
        $s = self::ffi()->new('rm_pauli_tableau');
        $s->n = $t->n;
        $s->bits = self::ffi()->cast('uint64_t *', $bits);
        $s->signs = self::ffi()->cast('uint64_t *', $signs);
        return self::$live[] = new Box($s, [$bits, $signs]);
    }

    /** Make an empty C tableau for n qubits. */
    public static function tabEmpty(int $n): Box
    {
        return self::tab(new Tableau($n, [], []));
    }

    /** Read a C tableau. */
    public static function readTab(Box $b): Tableau
    {
        $n = (int) $b->obj->n;
        $w = self::words($n);
        return new Tableau(
            $n,
            self::readU64($b->keep[0], 4 * $n * $w),
            self::readU64($b->keep[1], self::words(2 * $n)),
        );
    }

    /** Make a C array of gates with room for $cap entries. */
    public static function gates(array $gates, int $cap = 0): \FFI\CData
    {
        $cap = max(1, $cap, count($gates));
        $a = self::ffi()->new("rm_pauli_gate[$cap]");
        foreach (array_values($gates) as $i => $g) {
            $a[$i]->kind = $g->kind;
            $a[$i]->a = $g->a;
            $a[$i]->b = $g->b;
        }
        return $a;
    }

    /** Read $count gates from a C array. */
    public static function readGates(\FFI\CData $a, int $count): array
    {
        $out = [];
        for ($i = 0; $i < $count; $i++) {
            $out[] = new Gate((int) $a[$i]->kind, (int) $a[$i]->a, (int) $a[$i]->b);
        }
        return $out;
    }

    /** Make a C size_t. */
    public static function sizeT(): \FFI\CData
    {
        return self::ffi()->new('size_t');
    }

    /** Make a C int32_t. */
    public static function int32(): \FFI\CData
    {
        return self::ffi()->new('int32_t');
    }

    /** Call a C function that has a detail argument; throw a PauliException on an error code. */
    public static function call(string $fn, mixed ...$args): void
    {
        try {
            self::invoke($fn, ...$args);
        } finally {
            self::$live = [];
        }
    }

    private static function invoke(string $fn, mixed ...$args): void
    {
        $f = self::ffi();
        $d = $f->new('rm_pauli_error_detail');
        $args[] = \FFI::addr($d);
        $code = $f->$fn(...$args);
        if ($code !== 0) {
            throw self::error($fn, $code, $d);
        }
    }

    /** Call a size function (n in, one size_t out). */
    public static function size(string $fn, int $n): int
    {
        $out = self::sizeT();
        self::invoke($fn, $n, \FFI::addr($out));
        return (int) $out->cdata;
    }

    private static function text(\FFI\CData $chars, int $max): string
    {
        $s = \FFI::string($chars, $max);
        $end = strpos($s, "\0");
        return $end === false ? $s : substr($s, 0, $end);
    }

    private static function error(string $fn, int $code, \FFI\CData $d): PauliException
    {
        $f = self::ffi();
        $kindNumber = $f->rm_pauli_error_kind($code);
        $kind = ErrorKind::tryFrom($kindNumber) ?? ErrorKind::UnknownError;
        $set = (int) $d->set;
        $reason = self::text($d->reason, 128);
        $field = self::text($d->field, 32);
        $position = intdiv($code, 256) - 1;
        $message = $fn . ': ' . (string) $f->rm_pauli_error_kind_name($code)
            . ($reason !== '' ? ': ' . $reason : '');
        return new PauliException(
            $message,
            $kind,
            $code,
            $code >= 256 ? $position : null,
            $field !== '' ? $field : null,
            $reason !== '' ? $reason : null,
            ($set & 1) !== 0 ? (int) $d->expected : null,
            ($set & 2) !== 0 ? (int) $d->found : null,
            ($set & 4) !== 0 ? (int) $d->index : null,
            ($set & 8) !== 0 ? (float) $d->expected_value : null,
            ($set & 16) !== 0 ? (float) $d->found_value : null,
        );
    }
}
