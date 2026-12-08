package cgt

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-cgt-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "\nversion = \""+Version+"\"\n") {
		t.Fatalf("Version %q differs from Cargo.toml", Version)
	}
	data, err = os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-cgt-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected module: %s", data)
	}
	if _, err = os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum must not exist: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "a", Reason: "x"}
	missing := &NoValueError{Reason: "r"}
	for _, tc := range []struct {
		err, own, other error
		text            string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input a: x"},
		{missing, ErrNoValue, ErrInvalidInput, "no value: r"},
	} {
		wrapped := fmt.Errorf("context: %w", tc.err)
		if tc.err.Error() != tc.text || !errors.Is(wrapped, tc.own) || errors.Is(wrapped, tc.other) || errors.Is(wrapped, errors.New("unrelated")) {
			t.Fatalf("incorrect error behavior: %v", wrapped)
		}
	}
	var gotInvalid *InvalidInputError
	if !errors.As(fmt.Errorf("context: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("InvalidInputError fields lost")
	}
	var gotMissing *NoValueError
	if !errors.As(fmt.Errorf("context: %w", missing), &gotMissing) || *gotMissing != *missing {
		t.Fatal("NoValueError fields lost")
	}
}

func TestFixtureRead(t *testing.T) {
	table, err := fixture.Read("../tests/fixtures/exact.tsv")
	if err != nil {
		t.Fatal(err)
	}
	want := []string{"function", "case", "args", "error", "o", "x"}
	if len(table.Rows) != 1961 || !reflect.DeepEqual(table.Columns, want) {
		t.Fatalf("unexpected table: %v, %d rows", table.Columns, len(table.Rows))
	}
	for i, name := range want {
		if table.Col(name) != i {
			t.Errorf("Col(%q) != %d", name, i)
		}
	}
	if table.Col("absent") != -1 {
		t.Fatal("missing column found")
	}
	for _, text := range []string{"# comment\na\tb\n1\n", "a\tb\n1\t2\t3\n", "# no header\n", "a\tb\n1\t2\n\n"} {
		if _, readErr := fixture.Read(writeTable(t, text)); readErr == nil {
			t.Errorf("accepted malformed table %q", text)
		}
	}
	table, err = fixture.Read(writeTable(t, "# comment\na\tb\n# another comment\n1\t\n"))
	if err != nil || !reflect.DeepEqual(table.Columns, []string{"a", "b"}) || !reflect.DeepEqual(table.Rows, [][]string{{"1", ""}}) {
		t.Fatalf("comments or empty field: %v, %v", table, err)
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "absent.tsv")); err == nil {
		t.Fatal("accepted missing file")
	}
}

func writeTable(t *testing.T, text string) string {
	t.Helper()
	path := filepath.Join(t.TempDir(), "table.tsv")
	if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
		t.Fatal(err)
	}
	return path
}

func TestFixtureFloats(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		v, ok, err := fixture.Float(field)
		if field == "bad" {
			if err == nil {
				t.Fatal("accepted invalid float")
			}
			continue
		}
		if err != nil || ok != (field != "-") || (field == "nan" && !math.IsNaN(v)) || (field == "inf" && !math.IsInf(v, 1)) || (field == "-inf" && !math.IsInf(v, -1)) || (field == "1.25" && v != 1.25) {
			t.Errorf("Float(%q) = %v, %v, %v", field, v, ok, err)
		}
	}
}

func TestFixtureFloatLists(t *testing.T) {
	for _, sep := range []string{",", ";"} {
		got, err := fixture.Floats("1"+sep+"2.5", sep)
		if err != nil || !reflect.DeepEqual(got, []float64{1, 2.5}) {
			t.Fatalf("Floats: %v, %v", got, err)
		}
	}
	if got, err := fixture.Floats("-", ","); err != nil || len(got) != 0 {
		t.Fatalf("absent list: %v, %v", got, err)
	}
	for _, field := range []string{"bad", "1,bad", "1,-", "1,"} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Errorf("accepted invalid list %q", field)
		}
	}
}
