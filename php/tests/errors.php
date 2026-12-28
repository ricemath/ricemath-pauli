<?php

declare(strict_types=1);

// Errors: the kind and the fields of the exception, and a random source that throws.

require __DIR__ . '/support.php';

use RiceMath\Pauli\ErrorKind;
use RiceMath\Pauli\Pauli;
use RiceMath\Pauli\PauliException;

try {
    Pauli::parsePauli('QQ');
    fail('parsePauli accepted QQ');
} catch (PauliException $e) {
    check($e->kind === ErrorKind::Parse, 'parse error kind');
    check($e->statusCode % 256 === 4, 'parse status code');
    check($e->reason !== null && $e->reason !== '', 'the reason is set');
    check(str_contains($e->getMessage(), 'rm_pauli_parse_pauli'), 'the message names the function');
}

try {
    Pauli::tableauBitsLen(0);
    fail('tableauBitsLen accepted 0');
} catch (PauliException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'invalid input kind');
    check($e->argumentPosition === 0, 'argument position of n');
}

try {
    Pauli::product(Pauli::parsePauli('+XX'), Pauli::parsePauli('+X'));
    fail('product accepted two sizes');
} catch (PauliException $e) {
    check($e->kind === ErrorKind::SizeMismatch, 'size mismatch kind');
}

try {
    Pauli::applyH(Pauli::tableauIdentity(2), 5);
    fail('applyH accepted qubit 5');
} catch (PauliException $e) {
    check($e->kind === ErrorKind::InvalidInput, 'qubit out of range');
}

// A random source that throws: the same exception comes out, and the program goes on.
$thrown = new LogicException('source failed');
try {
    Pauli::randomPauli(4, static function () use ($thrown): int {
        throw $thrown;
    });
    fail('the exception of the source was lost');
} catch (LogicException $e) {
    check($e === $thrown, 'the same exception is thrown again');
}
check(Pauli::randomPauli(4, static fn (): int => 7)->n === 4, 'the program goes on after the exception');
echo "errors: the exceptions have the right kind and fields\n";
