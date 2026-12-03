Plan: add go/cgo (doc.go, paulicgo.go, paulicgo_test.go) over the C header, and update docs/go.md.
Wrappers copy Go slices into C memory per call (cgo pointer rules), map C error detail to pauli error types.
Tests replay sizes, gates, ops, paulis fixtures for cgo vs pure Go; 8-goroutine test; 4 benchmarks.
- Read header, errors, fixtures; now writing code. Go is at ~/.local/go/bin.
- 2026-12-03T13:56:48Z launcher: no commit for 60 s; 300 s elapsed. Files changed so far: docs/go.md, docs/worker-notes/demand-377ddbfe3abb4d7ba6b1eeabacf0fccd.md, go/cgo/doc.go, go/cgo/paulicgo.go, go/cgo/paulicgo_test.go.
- 2026-12-03T13:57:48Z launcher: no commit for 60 s; 360 s elapsed. Files changed so far: docs/go.md, docs/worker-notes/demand-377ddbfe3abb4d7ba6b1eeabacf0fccd.md, go/cgo/doc.go, go/cgo/paulicgo.go, go/cgo/paulicgo_test.go.
- 2026-12-03T13:58:48Z launcher: no commit for 60 s; 420 s elapsed. Files changed so far: docs/go.md, docs/worker-notes/demand-377ddbfe3abb4d7ba6b1eeabacf0fccd.md, go/cgo/doc.go, go/cgo/paulicgo.go, go/cgo/paulicgo_test.go.
- 2026-12-03T13:59:49Z launcher: no commit for 60 s; 481 s elapsed. Files changed so far: docs/go.md, docs/worker-notes/demand-377ddbfe3abb4d7ba6b1eeabacf0fccd.md, go/cgo/doc.go, go/cgo/paulicgo.go, go/cgo/paulicgo_test.go.
- 2026-12-03T14:00:49Z launcher: no commit for 60 s; 541 s elapsed. Files changed so far: docs/go.md, docs/worker-notes/demand-377ddbfe3abb4d7ba6b1eeabacf0fccd.md, go/cgo/doc.go, go/cgo/paulicgo.go, go/cgo/paulicgo_test.go.
- 2026-12-03T14:01:49Z launcher: no commit for 60 s; 601 s elapsed. Files changed so far: docs/go.md, docs/worker-notes/demand-377ddbfe3abb4d7ba6b1eeabacf0fccd.md, go/cgo/doc.go, go/cgo/paulicgo.go, go/cgo/paulicgo_test.go.
- 2026-12-03T14:02:49Z launcher: no commit for 60 s; 661 s elapsed. Files changed so far: docs/go.md, docs/worker-notes/demand-377ddbfe3abb4d7ba6b1eeabacf0fccd.md, go/cgo/doc.go, go/cgo/paulicgo.go, go/cgo/paulicgo_test.go.
- 2026-12-03T14:03:50Z launcher: no commit for 60 s; 722 s elapsed. Files changed so far: docs/go.md, docs/worker-notes/demand-377ddbfe3abb4d7ba6b1eeabacf0fccd.md, go/cgo/doc.go, go/cgo/paulicgo.go, go/cgo/paulicgo_test.go.
- 2026-12-03T14:04:50Z launcher: no commit for 60 s; 782 s elapsed. Files changed so far: docs/go.md, docs/worker-notes/demand-377ddbfe3abb4d7ba6b1eeabacf0fccd.md, go/cgo/doc.go, go/cgo/paulicgo.go, go/cgo/paulicgo_test.go.
- 2026-12-03T14:05:50Z launcher: no commit for 60 s; 842 s elapsed. Files changed so far: docs/go.md, docs/worker-notes/demand-377ddbfe3abb4d7ba6b1eeabacf0fccd.md, go/cgo/doc.go, go/cgo/paulicgo.go, go/cgo/paulicgo_test.go.
- 2026-12-03T14:07:20Z launcher: no commit for 60 s; 932 s elapsed. Files changed so far: docs/go.md, docs/worker-notes/commit-msg-9.txt, docs/worker-notes/demand-377ddbfe3abb4d7ba6b1eeabacf0fccd.md, go/cgo/doc.go, go/cgo/paulicgo.go, go/cgo/paulicgo_test.go.
- 2026-12-03T14:08:20Z launcher: no commit for 60 s; 992 s elapsed. Files changed so far: docs/go.md, docs/worker-notes/commit-msg-9.txt, docs/worker-notes/demand-377ddbfe3abb4d7ba6b1eeabacf0fccd.md, go/cgo/doc.go, go/cgo/paulicgo.go, go/cgo/paulicgo_test.go.
