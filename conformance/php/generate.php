<?php

// Runs every case in ../cases through hedronium/spaceless-blade, each in its own PHP process (render.php),
// and writes ../fixtures/<group>.json with a provenance header. Run through `scripts/kit parity regenerate`.

declare(strict_types=1);

if (setlocale(LC_ALL, 'C') === false) {
    fwrite(STDERR, "could not set the C locale\n");
    exit(2);
}

require __DIR__ . '/vendor/autoload.php';

const PROVIDER = 'hedronium\\SpacelessBlade\\SpacelessBladeProvider';

$casesDir = dirname(__DIR__) . '/cases';
$outDir = dirname(__DIR__) . '/fixtures';
if (! is_dir($outDir) && ! mkdir($outDir, 0o755)) {
    fwrite(STDERR, "could not create the fixtures directory\n");
    exit(2);
}

$installed = json_decode((string) file_get_contents(__DIR__ . '/vendor/composer/installed.json'), true, 512, JSON_THROW_ON_ERROR);
$versions = [];
foreach ($installed['packages'] ?? $installed as $package) {
    $versions[$package['name']] = $package['version'];
}
ksort($versions);

$files = glob($casesDir . '/*.json') ?: [];
sort($files);
$count = 0;
foreach ($files as $file) {
    $group = basename($file, '.json');
    $document = json_decode((string) file_get_contents($file), true, 512, JSON_THROW_ON_ERROR);
    $out = [];
    foreach (array_keys($document['cases']) as $index) {
        $out[] = render($file, (int) $index);
        $count++;
    }
    $fixture = [
        'generated_by' => [
            'generator' => 'conformance/php/generate.php',
            'php' => PHP_VERSION,
            'locale' => 'C',
            'provider' => PROVIDER,
            'packages' => $versions,
        ],
        'group' => $group,
        'cases' => $out,
    ];
    file_put_contents(
        "$outDir/$group.json",
        json_encode($fixture, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR) . "\n",
    );
}

echo "$count cases\n";

/** Renders one case in a fresh PHP process and returns its result; any PHP failure stops the regeneration. */
function render(string $file, int $index): array
{
    $process = proc_open(
        [PHP_BINARY, __DIR__ . '/render.php', $file, (string) $index],
        [1 => ['pipe', 'w'], 2 => ['pipe', 'w']],
        $pipes,
    );
    if (! is_resource($process)) {
        throw new RuntimeException('could not start PHP');
    }
    $stdout = (string) stream_get_contents($pipes[1]);
    $stderr = (string) stream_get_contents($pipes[2]);
    fclose($pipes[1]);
    fclose($pipes[2]);
    $code = proc_close($process);
    if ($code !== 0) {
        throw new RuntimeException(trim($stderr) ?: "render.php exited with code $code");
    }
    $row = json_decode($stdout, true, 512, JSON_THROW_ON_ERROR);
    if (! is_array($row) || ! isset($row['id'])) {
        throw new RuntimeException("render.php returned no result for case $index of $file");
    }

    return $row;
}
