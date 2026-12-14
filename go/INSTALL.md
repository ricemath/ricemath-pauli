# Install the Go package pauli

## Requirements

- Go 1.24 or newer. This is the `go` line of [go.mod](go.mod).
- No C compiler. The package is pure Go and uses the standard library only.

## Install

Run this command in your module:

```sh
go get ricemath.com/pauli@latest
```

To fix a version, use `@v<version>`, for example `go get ricemath.com/pauli@v0.1.1`.

Import line:

```go
import "ricemath.com/pauli"
```

## Check

Put this program in a file `main.go` in your module. Then run `go run .`.

```go
package main

import (
	"fmt"

	"ricemath.com/pauli"
)

func main() {
	fmt.Println(pauli.Version)
}
```

It prints the version of the package.

## Direct access

With `GOPROXY=direct`, use Go 1.25 or later. The go-import page of ricemath.com names the `go/` folder of the repository, and Go reads that from 1.25.

## Offline builds

Run `go mod vendor` in your module while you have network access. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-pauli
cd ricemath-pauli/go
go test ./...
```

Some tests read files of the repository outside `go/`. They run only in a clone.

## For maintainers

The folder `cgo/` holds the optional package `paulicgo`. It calls the Rust library through the C interface. Build it with the build tag `ricemath_capi` and cgo enabled. Build the Rust static library first. See the technical notes in [README.md](README.md).
