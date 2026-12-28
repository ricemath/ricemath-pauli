<?php

declare(strict_types=1);

// Each function of the C headers needs a call in the wrapper (php/src) or a line in
// php/not-in-this-package.tsv. The names are read from the headers when the test runs.
// Then the wrapper methods run on a small example.

require __DIR__ . '/support.php';

use RiceMath\Pauli\Gate;
use RiceMath\Pauli\Pauli;

$header = file_get_contents(repoRoot() . '/capi/include/ricemath_pauli.h');
check($header !== false, 'cannot read the C header');
preg_match_all('/^(?!typedef)[^\n]*\brm_pauli_([a-z0-9_]+)\(/m', $header, $m);
$names = array_values(array_unique($m[1]));
check($names !== [], 'no function name was found in the C headers');

$source = '';
foreach (glob(__DIR__ . '/../src/*.php') ?: [] as $file) {
    $source .= (string) file_get_contents($file);
}
$excluded = [];
$tsv = file(__DIR__ . '/../not-in-this-package.tsv', FILE_IGNORE_NEW_LINES);
foreach ($tsv === false ? [] : $tsv as $line) {
    if ($line === '' || $line[0] === '#') {
        continue;
    }
    $cells = explode("\t", $line);
    check(count($cells) === 2 && $cells[1] !== '', "not-in-this-package.tsv: bad line: $line");
    $excluded[$cells[0]] = $cells[1];
}
$missing = [];
foreach ($names as $name) {
    $called = str_contains($source, "'rm_pauli_$name'") || str_contains($source, "->rm_pauli_$name(");
    if (!$called && !isset($excluded["rm_pauli_$name"]) && !isset($excluded[$name])) {
        $missing[] = "rm_pauli_$name";
    }
}
if ($missing !== []) {
    fail('functions with no PHP call and no line in not-in-this-package.tsv: ' . implode(', ', $missing));
}
echo 'coverage: each function of the C headers has a call or a reason (' . count($excluded) . " excluded)\n";

// Run the wrappers.
$t = Pauli::tableauIdentity(3);
$one = ['applyH', 'applyS', 'applySDag', 'applyX', 'applyY', 'applyZ', 'applySqrtX', 'applySqrtXDag',
    'applySqrtY', 'applySqrtYDag'];
foreach ($one as $f) {
    $u = Pauli::$f($t, 1);
    check($u->n === 3, "$f gave a bad tableau");
}
$two = ['applyCx', 'applyCy', 'applyCz', 'applySwap', 'applyIswap', 'applyIswapDag', 'applySqrtXx',
    'applySqrtXxDag', 'applySqrtYy', 'applySqrtYyDag', 'applySqrtZz', 'applySqrtZzDag'];
foreach ($two as $f) {
    $u = Pauli::$f($t, 0, 2);
    check($u->n === 3, "$f gave a bad tableau");
}
check(Pauli::isSymplectic(3, $t->bits), 'identity bits are symplectic');
check(Pauli::version() !== '', 'empty version');
check(Pauli::errorKindName(4) === 'parse', 'error kind name');
check(Pauli::errorKind(4 + 256)->name === 'Parse', 'error kind');

$p = Pauli::parsePauli('-XZY');
check(Pauli::writePauli($p) === '-XZY', 'write_pauli');
check(Pauli::writePauliReversed($p) === '-YZX', 'write_pauli_reversed');
check(Pauli::parsePauliReversed('-YZX') == $p, 'parse_pauli_reversed');
$sparse = Pauli::writePauliSparse($p);
check(Pauli::parsePauliSparse($sparse, 3) == $p, "sparse text $sparse");
check(Pauli::letter($p, 1) === Pauli::LETTER_Z, 'letter');
check(Pauli::weight(Pauli::setLetter($p, 0, Pauli::LETTER_I)) === 2, 'set_letter');
check(Pauli::identity(4)->n === 4, 'identity');

$circuit = [new Gate(Pauli::GATE_H, 0), new Gate(Pauli::GATE_CX, 0, 1), new Gate(Pauli::GATE_S, 2)];
$tab = Pauli::applyCircuit(Pauli::tableauIdentity(3), $circuit);
$back = Pauli::invertCircuit(3, $circuit);
check(Pauli::applyCircuit($tab, $back) == Pauli::tableauIdentity(3), 'invert_circuit');
check(count(Pauli::cancelInversePairs(3, [new Gate(Pauli::GATE_H, 0), new Gate(Pauli::GATE_H, 0)])) === 0, 'cancel');
check(Pauli::tableauRow($tab, 0)->n === 3, 'tableau_row');
check(Pauli::conjugateInverse($tab, Pauli::conjugate($tab, $p)) == $p, 'conjugate_inverse');
check(Pauli::compose($tab, Pauli::inverse($tab)) == Pauli::tableauIdentity(3), 'compose and inverse');
check(Pauli::applyCircuit(Pauli::tableauIdentity(3), Pauli::synthesize($tab)) == $tab, 'synthesize');
check(Pauli::propagatePauliBack($circuit, Pauli::propagatePauli($circuit, $p)) == $p, 'propagate');
$z = Pauli::pauliToZCircuit($p);
$moved = Pauli::propagatePauli($z->gates, $p);
check(Pauli::weight($moved) === 1 && Pauli::letter($moved, $z->target) === Pauli::LETTER_Z, 'pauli_to_z_circuit');
check(Pauli::stateWorkLen(3) > 0 && Pauli::canonicalRowsLen(3) > 0 && Pauli::pauliToZBound(3) > 0, 'sizes');

$seed = 12345;
$source = static function () use (&$seed): int {
    // xorshift64: the shifts wrap in PHP, and the mask undoes the sign extension of >>.
    $seed ^= $seed << 13;
    $seed ^= ($seed >> 7) & 0x01FFFFFFFFFFFFFF;
    $seed ^= $seed << 17;
    return $seed;
};
$rc = Pauli::randomClifford(3, $source);
check(Pauli::isSymplectic(3, $rc->bits), 'random_clifford is symplectic');
check(Pauli::randomPauli(5, $source)->n === 5, 'random_pauli');
check(Pauli::weight(Pauli::randomPauliNonidentity(5, $source)) > 0, 'random_pauli_nonidentity');

// States: a Bell pair.
$s = Pauli::zeroState(2);
$s = Pauli::stateApplyGate($s, new Gate(Pauli::GATE_H, 0));
$s = Pauli::stateApplyCircuit($s, [new Gate(Pauli::GATE_CX, 0, 1)]);
check(Pauli::expectation($s, Pauli::parsePauli('+XX')) === 1, 'expectation XX');
check(Pauli::expectation($s, Pauli::parsePauli('+ZI')) === 0, 'expectation ZI');
$m1 = Pauli::measureZ($s, 0, true);
$m2 = Pauli::measureZ($m1->state, 1, false);
check($m1->random && !$m2->random && $m1->outcome === $m2->outcome, 'measure_z of a Bell pair');
$mp = Pauli::measurePauli($s, Pauli::parsePauli('+XX'), false);
check(!$mp->random && !$mp->outcome, 'measure_pauli');
$r = Pauli::resetZ($s, 0, false);
check(Pauli::expectation($r->state, Pauli::parsePauli('+ZI')) === 1, 'reset_z');
check(Pauli::statesEqual($s, $s) && !Pauli::statesEqual($s, Pauli::zeroState(2)), 'states_equal');
$canon = Pauli::stabilizerCanonicalForm($s);
check(count($canon[0]) === Pauli::canonicalRowsLen(2), 'stabilizer_canonical_form');
echo "coverage: the wrappers ran\n";
