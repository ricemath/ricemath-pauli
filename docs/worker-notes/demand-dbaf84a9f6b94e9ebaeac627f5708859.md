I will add focused C API regression tests for the listed surviving mutations.
I will keep production code and generated fixtures unchanged.
I will check the available mutation tool, prove selected mutations fail, and run the project gate.
The mutation tool is available; the baseline has 295 mutants and runs with two jobs and a ten-second timeout to bound hangs. I identified exported circuit paths and private test helpers needing assertions.
Added exported inverse/reduction/replay, null-array, text-capacity and kind-name tests, plus helper assertions and a reversible check of the test mixer. Focused tests are compiling now.
