// Package fixture reads the shared tab-separated reference tables.
package fixture

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

// Table holds a header and rows with the same number of fields.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read reads a table, skipping comment lines beginning with #.
func Read(path string) (*Table, error) {
	//nolint:gosec // The caller deliberately selects a local fixture file to read.
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	table := &Table{}
	for i, line := range strings.Split(strings.TrimSuffix(string(data), "\n"), "\n") {
		line = strings.TrimSuffix(line, "\r")
		if strings.HasPrefix(line, "#") {
			continue
		}
		if table.Columns == nil {
			if line == "" {
				return nil, fmt.Errorf("fixture line %d: empty header", i+1)
			}
			table.Columns = strings.Split(line, "\t")
			continue
		}
		fields := strings.Split(line, "\t")
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture line %d: got %d fields, want %d", i+1, len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture has no column header")
	}
	return table, nil
}

// Col returns the column index, or -1 if the name is absent.
func (t *Table) Col(name string) int {
	for i, column := range t.Columns {
		if column == name {
			return i
		}
	}
	return -1
}

// Float parses a number; a dash denotes an absent value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a separated list; a dash denotes no values.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	parts := strings.Split(field, sep)
	values := make([]float64, len(parts))
	for i, part := range parts {
		v, err := strconv.ParseFloat(part, 64)
		if err != nil {
			return nil, fmt.Errorf("fixture list element %d: %w", i, err)
		}
		values[i] = v
	}
	return values, nil
}
