package main

import (
	"errors"
	"fmt"

	cgt "ricemath.com/cgt"
)

func main() {
	_, err := cgt.NimInverse(0)
	fmt.Println("invalid input:", errors.Is(err, cgt.ErrInvalidInput))
	var detail *cgt.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Println("error:", err)
}
