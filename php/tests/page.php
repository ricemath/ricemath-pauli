<?php

declare(strict_types=1);

// Page: php/README.md has no "in preparation" line. Each php block that is followed by "Output:"
// and a text block runs, and its output is compared with the text of the page.

require __DIR__ . '/support.php';

$page = file_get_contents(__DIR__ . '/../README.md');
check($page !== false, 'cannot read php/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page is still marked in preparation');
preg_match_all('/```php\n(.*?)```\n\nOutput:\n\n```text\n(.*?)```/s', $page, $m, PREG_SET_ORDER);
check($m !== [], 'the page has no example with an output');

$dir = repoRoot() . '/target/php';
if (!is_dir($dir)) {
    mkdir($dir, 0777, true);
}
$autoload = var_export(__DIR__ . '/../src/autoload.php', true);
$flags = ' -d ffi.enable=1 -d error_reporting=-1 ';
foreach ($m as $i => [, $code, $want]) {
    $code = str_replace("require __DIR__ . '/vendor/autoload.php';", "require $autoload;", $code, $replaced);
    check($replaced === 1, "example $i must have: require __DIR__ . '/vendor/autoload.php';");
    $file = "$dir/example_$i.php";
    file_put_contents($file, $code);
    $out = [];
    exec(escapeshellarg(PHP_BINARY) . $flags . escapeshellarg($file) . ' 2>&1', $out, $status);
    check($status === 0, "example $i exited with $status");
    $got = implode("\n", $out);
    check($got === rtrim($want), "example $i output differs:\n$got\nwanted:\n$want");
}
echo 'page: ' . count($m) . " examples ran and agree with the page\n";
