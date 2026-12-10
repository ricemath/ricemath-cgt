# Install

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler. The package is pure Go.

## Install the module

```sh
go get ricemath.com/cgt@latest
```

To use a fixed version, run `go get ricemath.com/cgt@v0.1.1`.

Import the package with:

```go
import "ricemath.com/cgt"
```

## Check the install

```go
package main

import (
	"fmt"

	"ricemath.com/cgt"
)

func main() { fmt.Println(cgt.NimProduct(2, 3)) }
```

The program prints `1`.

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` in your module. Then build with `-mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-cgt
cd ricemath-cgt/go
go test ./...
```

The repository-only tests run only in a clone.

## For maintainers

The optional cgo package is in the folder cgo. It needs a C compiler and the static library of the Rust crate capi. Its build tag is `ricemath_capi`.
