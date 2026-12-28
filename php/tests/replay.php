<?php

declare(strict_types=1);

// Replays the fixtures of tests/fixtures, as the Java ReplayTest does. Run from any folder.
// The fixtures hold exact text, so a result agrees only when its text is equal. There is no
// tolerance, and there are no double or float forms: the library uses whole numbers and bits only.

require __DIR__ . '/support.php';

use RiceMath\Pauli\Gate;
use RiceMath\Pauli\Pauli;
use RiceMath\Pauli\PauliException;

$failed = [];
$rows = 0;

/** Compare the result of a function with the expected text. */
function row(string $file, array $cells, string $expected, callable $f): void
{
    global $failed, $rows;
    $rows++;
    try {
        $got = (string) $f();
    } catch (PauliException) {
        $got = 'ERROR';
    } catch (Throwable $e) {
        $got = 'CRASH ' . $e->getMessage();
    }
    if ($got !== $expected) {
        $failed[] = "$file " . implode(' | ', $cells) . " => $got";
    }
}

function gateOf(string $text): Gate
{
    $w = explode(' ', $text);
    $kind = match ($w[0]) {
        'H' => Pauli::GATE_H,
        'S' => Pauli::GATE_S,
        'SDG' => Pauli::GATE_S_DAG,
        'X' => Pauli::GATE_X,
        'Y' => Pauli::GATE_Y,
        'Z' => Pauli::GATE_Z,
        'CX' => Pauli::GATE_CX,
        'CZ' => Pauli::GATE_CZ,
        'SWAP' => Pauli::GATE_SWAP,
        default => fail("unknown gate $text"),
    };
    return new Gate($kind, (int) $w[1], isset($w[2]) ? (int) $w[2] : 0);
}

function get(array $columns, array $r, string $name): string
{
    return $r[array_search($name, $columns, true)];
}

[$c, $table] = readTable('gates.tsv');
foreach ($table as $r) {
    row('gates', $r, get($c, $r, 'o'), static function () use ($c, $r): string {
        $t = Pauli::parseTableau(get($c, $r, 'tableau'));
        $g = gateOf(get($c, $r, 'gate'));
        $viaGate = Pauli::applyGate($t, $g);
        $viaCircuit = Pauli::applyCircuit($t, [$g]);
        check($viaGate == $viaCircuit, 'gate and circuit differ');
        return (string) $viaGate;
    });
}

[$c, $table] = readTable('paulis.tsv');
foreach ($table as $r) {
    row('paulis', $r, get($c, $r, 'o'), static function () use ($c, $r): string {
        $a = Pauli::parsePauli(get($c, $r, 'a'));
        $bt = get($c, $r, 'b');
        return match (get($c, $r, 'function')) {
            'product' => (string) Pauli::product($a, Pauli::parsePauli($bt)),
            'commutes' => Pauli::commutes($a, Pauli::parsePauli($bt)) ? 'true' : 'false',
            'symplectic_inner_product' => (string) Pauli::symplecticInnerProduct($a, Pauli::parsePauli($bt)),
            'support' => ($q = Pauli::support($a)) === [] ? '-' : implode(',', $q),
            'weight' => (string) Pauli::weight($a),
            default => fail('unknown function ' . get($c, $r, 'function')),
        };
    });
}

[$c, $table] = readTable('ops.tsv');
foreach ($table as $r) {
    row('ops', $r, get($c, $r, 'o'), static function () use ($c, $r): string {
        $a = Pauli::parseTableau(get($c, $r, 'a'));
        return match (get($c, $r, 'function')) {
            'conjugate' => (string) Pauli::conjugate($a, Pauli::parsePauli(get($c, $r, 'b'))),
            'compose' => (string) Pauli::compose($a, Pauli::parseTableau(get($c, $r, 'b'))),
            'inverse' => (string) Pauli::inverse($a),
            default => fail('unknown function ' . get($c, $r, 'function')),
        };
    });
}

[$c, $table] = readTable('sizes.tsv');
foreach ($table as $r) {
    row('sizes', $r, get($c, $r, 'o'), static function () use ($c, $r): string {
        $n = (int) get($c, $r, 'n');
        return (string) match (get($c, $r, 'function')) {
            'words' => Pauli::words($n),
            'tableau_bits_len' => Pauli::tableauBitsLen($n),
            'tableau_signs_len' => Pauli::tableauSignsLen($n),
            'synthesis_bound' => Pauli::synthesisBound($n),
            default => fail('unknown function ' . get($c, $r, 'function')),
        };
    });
}

[$c, $table] = readTable('text.tsv');
foreach ($table as $r) {
    row('text', $r, get($c, $r, 'o'), static function () use ($c, $r): string {
        return match (get($c, $r, 'function')) {
            'parse_pauli' => (string) Pauli::parsePauli(get($c, $r, 'input')),
            'parse_tableau' => (string) Pauli::parseTableau(get($c, $r, 'input')),
            default => fail('unknown function ' . get($c, $r, 'function')),
        };
    });
}

// A function with no replay data is named here with the reason. It is not a failure.
$replayed = [
    'parse_pauli', 'parse_tableau', 'apply_gate', 'apply_circuit', 'product', 'commutes',
    'symplectic_inner_product', 'support', 'weight', 'conjugate', 'compose', 'inverse', 'words',
    'tableau_bits_len', 'tableau_signs_len', 'synthesis_bound',
];
$header = file_get_contents(repoRoot() . '/capi/include/ricemath_pauli.h');
preg_match_all('/^(?!typedef)[^\n]*\brm_pauli_([a-z0-9_]+)\(/m', (string) $header, $m);
check($m[1] !== [], 'no function name in the C headers');
foreach (array_diff(array_unique($m[1]), $replayed) as $name) {
    echo "no replay data: $name: tests/fixtures has no rows for it; coverage and errors tests call it\n";
}

if ($failed !== []) {
    foreach (array_slice($failed, 0, 20) as $line) {
        fwrite(STDERR, "$line\n");
    }
    fail('failed rows: ' . count($failed) . " of $rows");
}
check($rows > 0, 'no replay row was read');
echo "replay: $rows rows agree with the fixtures\n";
