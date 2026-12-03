package cgt_test

import (
	"errors"
	"fmt"

	cgt "github.com/ricemath/ricemath-cgt-rust/go"
)

func ExampleBlueRedStringValue() {
	// docs:start
	value, err := cgt.BlueRedStringValue([]bool{})
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("blue_red_string_value(empty): %s\n", value)
	// docs:end

	// Output:
	// blue_red_string_value(empty): 0
}

func ExampleNimProduct() {
	fmt.Printf("nim_product(0, 0): %d\n", cgt.NimProduct(0, 0))
	// Output:
	// nim_product(0, 0): 0
}

func ExampleNimWinningMove() {
	heap, size, found := cgt.NimWinningMove([]uint64{})
	fmt.Printf("nim_winning_move(empty): found %t heap %d size %d\n", found, heap, size)
	// Output:
	// nim_winning_move(empty): found false heap 0 size 0
}

func ExampleSubtractionGrundy() {
	out := make([]uint32, 60)
	if err := cgt.SubtractionGrundy([]uint32{1}, out); err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("subtraction_grundy({1}, 60): %v\n", out)
	// Output:
	// subtraction_grundy({1}, 60): [0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1 0 1]
}

func Example_errors() {
	// docs:start
	_, err := cgt.NimInverse(0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, cgt.ErrInvalidInput))
	var detail *cgt.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
	// docs:end

	// Output:
	// invalid input: true
	// argument: a; reason: the nimber 0 has no inverse
	// error: invalid input a: the nimber 0 has no inverse
}
