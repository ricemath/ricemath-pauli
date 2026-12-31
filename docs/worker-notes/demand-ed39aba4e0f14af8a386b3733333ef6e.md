I will inspect the soname test and release workflow for the requested platform gaps.
I will update library lookup and skip behavior only where the task permits it.
I will check CI ordering for native and emulated jobs, then run focused validation.
The initial focused test failed as expected without a built shared library. I added target-profile lookup using the running test executable, since Cargo does not guarantee TARGET in test-process env. Native release build plus soname tests passed; I am rerunning after that lookup adjustment and checking the workflow diff.
The updated release soname test and rustfmt check pass. A missing-library simulation unexpectedly found the existing release artifact through the required release/ fallback, so it did not exercise the skip branch; CI Alpine/emulated runs will exercise that branch when no shared object is emitted. Workflow now builds before its soname invocations.
Final review: focused release soname tests pass (2/2), formatting and diff whitespace checks pass. The full tools/gate.sh was not run because the packet explicitly prohibits it; finishing with the files and evidence recorded here.
