<?php

declare(strict_types=1);

// Helpers of the test programs. Each test exits with code 1 on a failure.

require __DIR__ . '/../src/autoload.php';

/** Print a failure and exit with code 1. */
function fail(string $message): never
{
    fwrite(STDERR, "FAIL: $message\n");
    exit(1);
}

/** Fail when the condition is false. */
function check(bool $ok, string $message): void
{
    if (!$ok) {
        fail($message);
    }
}

/** Return the root of the repository. */
function repoRoot(): string
{
    return dirname(__DIR__, 2);
}

/**
 * Read a table of tests/fixtures: the column names and the rows.
 *
 * @return array{list<string>, list<list<string>>}
 */
function readTable(string $name): array
{
    $lines = file(repoRoot() . '/tests/fixtures/' . $name, FILE_IGNORE_NEW_LINES);
    check($lines !== false, "cannot read $name");
    $data = array_values(array_filter($lines, static fn (string $l): bool => $l !== '' && $l[0] !== '#'));
    $columns = explode("\t", $data[0]);
    $rows = [];
    foreach (array_slice($data, 1) as $l) {
        $rows[] = explode("\t", $l);
    }
    return [$columns, $rows];
}
