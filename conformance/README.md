# Conformance

PHP is the oracle. The pinned PHP project in `php/` runs every case in `cases/` through
hedronium/spaceless-blade and writes the results to `fixtures/`. The Rust tests compare the package's
output with those fixtures.

```text
conformance/
├── cases/       inputs, one case per template scenario, each with a stable id
├── php/         the Composer project that pins hedronium/spaceless-blade v3.0.0 and Laravel 13.45.0
├── fixtures/    PHP's results, generated and committed, with provenance
└── generate.sh  the regeneration command named in parity.toml
```

## How PHP is run

`php/generate.php` starts a fresh PHP process for every case (`php/render.php`), which boots a Laravel
CLI application in the scratch directory with `LC_ALL` set to `C`. The package is loaded through Composer
package discovery: the run fails unless `hedronium\SpacelessBlade\SpacelessBladeProvider` was discovered
and registered exactly the `spaceless` and `endspaceless` directives. The case's views are written under
the scratch directory and `main` renders behind a sentinel output buffer.

## A case

`cases/<group>.json` holds a `cases` array. Each case has:

| Field | Meaning |
| --- | --- |
| `id` | Stable and unique across all groups |
| `template` | The PHP Blade template of the `main` view |
| `rust` | The oxblade template, when it differs from `template` (other expressions) |
| `views` | Other views by name, each with a `php` and a `rust` source |
| `data` | The view data, the same JSON for both sides |
| `html_data` | Keys of `data` that hold trusted HTML: echoed raw in PHP, passed as `Html` values in Rust |
| `php_throws` | The exception class PHP must throw while rendering the case |
| `php_registers_closer_again` | PHP registers `endspaceless` once more with a deliberately different handler before rendering, as a second package might; the output shows which handler ran |
| `php_shared_closer` | `spaceless-registered-last` or `other-registered-last`: a second block directive closes with `endspaceless` too, and PHP keeps the handler of whichever registered last |

Groups: `block`, `whitespace`, `rendered` and `directives` hold cases the port matches. `differences`
holds the cases where the port deliberately differs; the Rust expectations for them are in
`crates/oxblade-spaceless/tests/conformance.rs`, never in the fixtures.

## A result

`fixtures/<group>.json` has a `generated_by` object (generator, PHP version, locale, the provider class
and every Composer package with its version) and one entry per case:

- `id`, `html`, `buffers`: the change in output-buffer depth across the render. `0` means balanced. Above
  `0`, PHP left buffers open and `leaked` holds what they contained. Below `0`, PHP closed buffers under the
  sentinel, the sentinel included.
- `id`, `error`: the exception class, for a case whose `php_throws` names that class. The regeneration fails
  when such a case renders, or throws another class.

Nothing else is recorded: no scratch path and no error message. Laravel salts an unresolved `@parent` marker
at random, so a marker left in `html` or `leaked` is replaced by `##parent-placeholder##` where it stands.
The regeneration fails on any other exception and on a missing result.

`[fixtures] count` in `parity.toml` is the number of case ids across all fixture files.

## Regenerate

In the pinned image (`[environment] image` in `parity.toml`), then compare:

```sh
scripts/kit parity regenerate
scripts/kit parity check     # fails if the committed fixtures differ from what PHP generates
```

Never edit a fixture by hand. The php-parity skill describes cases, diffs and differences from PHP.
