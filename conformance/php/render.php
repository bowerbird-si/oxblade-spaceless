<?php

// Renders one case of a conformance group in a fresh PHP process, with hedronium/spaceless-blade loaded
// by package discovery, and prints the result as one JSON line. generate.php runs it; nobody else should.

declare(strict_types=1);

use Illuminate\Contracts\Console\Kernel;
use Illuminate\Contracts\Debug\ExceptionHandler;
use Illuminate\Foundation\Application;
use Illuminate\Support\Facades\Blade;
use Illuminate\Support\Facades\View;

// PCRE builds its character tables from the locale in effect when a pattern is first used.
if (setlocale(LC_ALL, 'C') === false || setlocale(LC_CTYPE, '0') !== 'C') {
    fwrite(STDERR, "could not set the C locale\n");
    exit(2);
}
date_default_timezone_set('UTC');

[$file, $index] = [$argv[1], (int) $argv[2]];
$document = json_decode((string) file_get_contents($file), true, 512, JSON_THROW_ON_ERROR);
if (! isset($document['cases'][$index])) {
    fwrite(STDERR, "no case $index in $file\n");
    exit(2);
}
$case = $document['cases'][$index];

require __DIR__ . '/vendor/autoload.php';

$scratch = sys_get_temp_dir() . '/oxblade-spaceless-' . bin2hex(random_bytes(6));
foreach (['', '/bootstrap/cache', '/compiled', '/views'] as $part) {
    if (! mkdir($scratch . $part, 0700, true) && $part !== '') {
        fwrite(STDERR, "could not create the scratch directory\n");
        exit(2);
    }
}
register_shutdown_function(static function () use ($scratch): void {
    $items = new RecursiveIteratorIterator(
        new RecursiveDirectoryIterator($scratch, FilesystemIterator::SKIP_DOTS),
        RecursiveIteratorIterator::CHILD_FIRST,
    );
    foreach ($items as $item) {
        $item->isDir() && ! $item->isLink() ? rmdir($item->getPathname()) : unlink($item->getPathname());
    }
    rmdir($scratch);
});

// The provider's boot() resolves the Blade compiler, which needs a compiled-view path that exists.
$_SERVER['VIEW_COMPILED_PATH'] = $scratch . '/compiled';
$_ENV['VIEW_COMPILED_PATH'] = $scratch . '/compiled';
putenv('VIEW_COMPILED_PATH=' . $scratch . '/compiled');

$app = Application::configure(basePath: __DIR__)->create();
$app->useBootstrapPath($scratch . '/bootstrap');
// A bare application has no exception handler; a case that throws is reported by this script instead.
$app->singleton(ExceptionHandler::class, static fn () => new class implements ExceptionHandler {
    public function report(Throwable $e): void {}

    public function shouldReport(Throwable $e): bool
    {
        return false;
    }

    public function renderForConsole($output, Throwable $e): void
    {
        fwrite(STDERR, 'PHP failed while booting: ' . get_class($e) . ': ' . $e->getMessage()
            . ' at ' . $e->getFile() . ':' . $e->getLine() . "\n");
        exit(1);
    }

    public function render($request, Throwable $e): never
    {
        throw $e;
    }
});
$app->make(Kernel::class)->bootstrap();
config([
    'app.debug' => false,
    'view.paths' => [],
    'view.compiled' => $scratch . '/compiled',
    'logging.default' => 'stderr',
]);

$provider = 'hedronium\\SpacelessBlade\\SpacelessBladeProvider';
$directives = array_keys(Blade::getCustomDirectives());
sort($directives);
if (
    ! array_key_exists($provider, $app->getLoadedProviders())
    || $directives !== ['endspaceless', 'spaceless']
) {
    fwrite(STDERR, 'package discovery did not register the two directives through ' . $provider . "\n");
    exit(2);
}

$write = static function (string $name, string $source) use ($scratch): void {
    $path = $scratch . '/views/' . str_replace('.', '/', $name) . '.blade.php';
    if (! is_dir(dirname($path)) && ! mkdir(dirname($path), 0700, true)) {
        throw new RuntimeException('could not create the view directory');
    }
    file_put_contents($path, $source);
};
foreach ($case['views'] ?? [] as $name => $sources) {
    $write((string) $name, $sources['php']);
}
if ($case['php_registers_closer_again'] ?? false) {
    // Blade's custom directives are a map: a name registered again replaces the earlier handler. The second
    // handler is deliberately different, so the output shows which of the two ran.
    Blade::directive('endspaceless', static fn () => "<?php echo '[replacement]' . ob_get_clean(); ?>");
}
$shared = $case['php_shared_closer'] ?? null;
if ($shared !== null) {
    // A second block directive with the same closer. Blade keeps one handler per directive name: the package
    // that registers last owns @endspaceless, whichever block it closes.
    $other = static fn () => "<?php echo '[other]' . ob_get_clean(); ?>";
    // The package's own closer, as its provider registered it: not a copy of the provider's code.
    $spaceless = Blade::getCustomDirectives()['endspaceless'];
    Blade::directive('other', static fn () => '<?php ob_start() ?>');
    if ($shared === 'spaceless-registered-last') {
        Blade::directive('endspaceless', $other);
        Blade::directive('endspaceless', $spaceless);
    } else {
        Blade::directive('endspaceless', $spaceless);
        Blade::directive('endspaceless', $other);
    }
}
$write('main', $case['template']);
View::addLocation($scratch . '/views');

// Laravel salts an unresolved @parent marker at random; only its position is a fact about PHP.
$normalize = static fn (string $html): string => (string) preg_replace(
    '/##parent-placeholder-[0-9a-f]{32}##/',
    '##parent-placeholder##',
    $html,
);

$expected = $case['php_throws'] ?? null; // The exception class PHP must throw, when the case expects one.
$result = ['id' => $case['id']];
$base = ob_get_level();
ob_start(); // The sentinel: what PHP leaves open, or takes from below, shows against it.
try {
    $result['html'] = $normalize(view('main', $case['data'] ?? [])->render());
} catch (Throwable $error) {
    while ($error instanceof Illuminate\View\ViewException && $error->getPrevious() !== null) {
        $error = $error->getPrevious();
    }
    $class = get_class($error);
    while (ob_get_level() > 0) {
        ob_end_clean();
    }
    if ($expected === null || $class !== $expected) {
        $what = $expected === null ? 'is not expected to throw' : "must throw $expected but threw $class";
        fwrite(STDERR, "{$case['id']}: PHP $what: " . $error->getMessage() . "\n");
        exit(1);
    }
    $result['error'] = $class;
}
if ($expected !== null && ! isset($result['error'])) {
    fwrite(STDERR, "{$case['id']}: PHP must throw $expected but rendered " . json_encode($result['html']) . "\n");
    exit(1);
}
if (! isset($result['error'])) {
    $after = ob_get_level();
    $leaked = '';
    while (ob_get_level() > $base) {
        $leaked = $normalize((string) ob_get_clean()) . $leaked;
    }
    // The change in output-buffer depth across the render. 0: balanced. Above 0: PHP left buffers open,
    // holding $leaked. Below 0: PHP closed buffers under the sentinel, the sentinel included.
    $result['buffers'] = $after - $base - 1;
    if ($leaked !== '') {
        $result['leaked'] = $leaked;
    }
}

echo json_encode($result, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR), "\n";
