package rounding

import (
	"bytes"
	"io/fs"
	"os"
	"strings"
	"testing"
)

// Given the module folder, when the licence files are read, then each is equal to the file of the root.
func TestLicenceFilesEqualTheRootFiles(t *testing.T) {
	for _, name := range []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"} {
		own, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Fatalf("go/%s: %v", name, err)
		}
		root, err := fs.ReadFile(os.DirFS(".."), name)
		if err != nil {
			t.Fatal(err)
		}
		if len(own) == 0 || !bytes.Equal(own, root) {
			t.Errorf("go/%s differs from ../%s", name, name)
		}
	}
}

// Given go.mod, when it is read, then the module path is ricemath.com/rounding.
func TestModulePath(t *testing.T) {
	b, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.HasPrefix(string(b), "module ricemath.com/rounding\n") {
		t.Errorf("unexpected go.mod start: %q", string(b))
	}
}
