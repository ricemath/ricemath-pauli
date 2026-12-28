<?php

declare(strict_types=1);

// Loader: RICEMATH_PAULI_LIB first, then php/lib, then the system search.
// The exception names what was tried.

require __DIR__ . '/support.php';

/** Run a small program in a new PHP process with the given library variable; return its output. */
function child(?string $lib): string
{
    $env = ['PATH' => (string) getenv('PATH')];
    if ($lib !== null) {
        $env['RICEMATH_PAULI_LIB'] = $lib;
    }
    $code = 'require ' . var_export(__DIR__ . '/../src/autoload.php', true) . ';'
        . 'try { echo RiceMath\Pauli\Pauli::words(65), "\n"; }'
        . ' catch (RiceMath\Pauli\PauliException $e) {'
        . ' echo "LOAD ", $e->kind->name, ": ", $e->getMessage(), "\n"; }';
    $cmd = [PHP_BINARY, '-d', 'ffi.enable=1', '-r', $code];
    $p = proc_open($cmd, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env);
    check(is_resource($p), 'cannot start php');
    $out = (string) stream_get_contents($pipes[1]);
    stream_get_contents($pipes[2]);
    proc_close($p);
    return trim($out);
}

$lib = getenv('RICEMATH_PAULI_LIB');
check($lib !== false && is_file($lib), 'RICEMATH_PAULI_LIB must name the built C library');
check(child($lib) === '2', 'the library of RICEMATH_PAULI_LIB loads');

$bad = child('/nonexistent/libricemath_pauli_capi.so');
check(str_starts_with($bad, 'LOAD LibraryNotFound'), "a bad path must give LibraryNotFound: $bad");
$e = strpos($bad, 'RICEMATH_PAULI_LIB: /nonexistent');
$d = strpos($bad, 'php/lib');
$s = strpos($bad, 'system search');
check($e !== false && $d !== false && $s !== false, "the message must name each place: $bad");
check($e < $d && $d < $s, "the places are in the order variable, php/lib, system: $bad");
echo "loader: the loader order and the error text are right\n";
