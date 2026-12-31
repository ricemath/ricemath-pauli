I will inspect the soname test and release workflow for the requested platform gaps.
I will update library lookup and skip behavior only where the task permits it.
I will check CI ordering for native and emulated jobs, then run focused validation.
The initial focused test failed as expected without a built shared library. I added target-profile lookup using the running test executable, since Cargo does not guarantee TARGET in test-process env. Native release build plus soname tests passed; I am rerunning after that lookup adjustment and checking the workflow diff.
