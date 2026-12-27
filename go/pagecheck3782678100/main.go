package main

import (
	"fmt"

	cgt "ricemath.com/cgt"
)

func main() {
	value, err := cgt.BlueRedStringValue([]bool{})
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("blue_red_string_value(empty): %s\n", value)
}
