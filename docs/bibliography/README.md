# Register of sources and methods

Every public function shows where its method comes from and how it works inside. A gap stays visible until it is closed.
`python3 -I tools/bibliography.py --check` (in the gate) finds a difference. `--write` makes the generated files.

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard,
  report, dataset, web, code), `authors`, `title`, `year`; when they exist `container`, `volume`, `issue`, `pages`,
  `publisher`, `edition`, `doi`, `url`; `checked` = where the data were checked and the date, or "no". A check of the
  data proves the publication, not that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`. A free function name that two
  modules use is written `["module::name"]`. `["Type::*"]` covers the plain accessors of a type; its key `covers`
  lists them. Keys: `kind`, `method` (`docs/methods/<module>.md#<heading>`), `refs` (a list of `{work, locator, read,
  via, role}`), `of` (same-as only).
- `read` is `direct`, `via` (then `via` = the key of the work that was read) or `none`. `role` is formula, algorithm,
  constants, range or see-also. A work that nobody read has `read = "none"` and `locator = "missing"`.
- `kind` is published, textbook, derived (this repository derives it), definition (a definition or simple helper),
  algorithm, constants or same-as (a bulk, `_u`, `_into` or typed form; `of` = the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the equation, the steps
  of the code, the range and errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
  `first-gaps.txt` holds the names at the start; it only gets shorter.

A function is complete when it is definition or derived with its section (the derivation is in the section), or
another kind with one ref that has a locator and `read` direct or via, or same-as a complete function.

## Generated files (do not edit by hand)

`works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, the `**Sources:**` line of each
function in `docs/pages/functions.md` and the `**Sources and methods:**` line of `README.md`.
