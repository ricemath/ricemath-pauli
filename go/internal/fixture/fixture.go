// Package fixture reads the shared tab-separated oracle fixtures.
package fixture

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

// Table holds a fixture's column names and rows.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comment lines and rejects rows with a different field count.
func Read(path string) (*Table, error) {
	data, err := os.ReadFile(path) //nolint:gosec // Fixture paths are chosen by the caller.
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	return Parse(data)
}

// Parse skips comments and checks the field count of fixture bytes.
func Parse(data []byte) (*Table, error) {
	table := &Table{}
	for i, line := range strings.Split(strings.TrimSuffix(string(data), "\n"), "\n") {
		line = strings.TrimSuffix(line, "\r")
		if strings.HasPrefix(line, "#") {
			continue
		}
		if len(data) == 0 {
			break
		}
		fields := strings.Split(line, "\t")
		if table.Columns == nil {
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture line %d: got %d fields, want %d", i+1, len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture has no header")
	}
	return table, nil
}

// Col returns the column index, or -1 when name is absent.
func (t *Table) Col(name string) int {
	for i, col := range t.Columns {
		if col == name {
			return i
		}
	}
	return -1
}

// Float parses a number; a dash denotes a missing value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a separated list; a dash denotes an absent list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, item := range fields {
		value, err := strconv.ParseFloat(item, 64)
		if err != nil {
			return nil, fmt.Errorf("fixture list item %d: %w", i, err)
		}
		values[i] = value
	}
	return values, nil
}
