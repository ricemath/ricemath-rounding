// Package fixture reads the shared tab-separated oracle tables.
package fixture

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

// Table contains the header columns and the data rows in source order.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comment lines and reads a tab-separated table with a header.
// It reports file errors, a missing header, or a row with the wrong field count.
// For example, Read("../../../tests/fixtures/values.tsv") reads the oracle table.
func Read(path string) (*Table, error) {
	data, err := os.ReadFile(path) //nolint:gosec // The caller supplies the fixture path.
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	table := &Table{}
	if len(data) == 0 {
		return nil, fmt.Errorf("fixture has no header")
	}
	for i, line := range strings.Split(strings.TrimSuffix(string(data), "\n"), "\n") {
		line = strings.TrimSuffix(line, "\r")
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		if table.Columns == nil {
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture line %d: %d fields, expected %d", i+1, len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture has no header")
	}
	return table, nil
}

// Col returns the first index of name, or -1 if it is absent. It cannot fail.
// For example, a table with Columns []string{"value"} has Col("value") == 0.
func (t *Table) Col(name string) int {
	for i, column := range t.Columns {
		if column == name {
			return i
		}
	}
	return -1
}

// Float parses a number, including nan, inf, and -inf.
// The field "-" gives (0, false, nil). Invalid numbers give an error and ok false.
// For example, Float("1.25") gives (1.25, true, nil).
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	if err != nil {
		return 0, false, fmt.Errorf("fixture float %q: %w", field, err)
	}
	return v, true, nil
}

// Floats splits a list at sep and parses each number with Float.
// The field "-" gives no items. Invalid or absent items give an error.
// For example, Floats("1,2", ",") gives []float64{1, 2} and no error.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	items := strings.Split(field, sep)
	values := make([]float64, 0, len(items))
	for _, item := range items {
		value, ok, err := Float(item)
		if err != nil {
			return nil, err
		}
		if !ok {
			return nil, fmt.Errorf("fixture list has an absent item")
		}
		values = append(values, value)
	}
	return values, nil
}
