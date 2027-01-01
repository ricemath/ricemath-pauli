Read the repository plan and rules, then inspect the existing C number-form generator.
Implement only the missing C forms and required language coverage exclusions.
Run focused generator, C/Rust, and lint checks; the factory owns the full gate.
The index contains 67 functions and every numeric form is absent (no real number); no C export or downstream exclusion is needed.
Added a failing C coverage test first; implementing index validation in the existing header generator and documenting absent forms.
