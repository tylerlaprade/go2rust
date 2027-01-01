package main

import (
	"os"
	"os/exec"
	"slices"
	"strings"
	"syscall"
	"testing"
	"unicode/utf16"
	"unsafe"
)

type keyEvent struct {
	kind                         uint16
	down                         int32
	repeat, key, scan, character uint16
	modifiers                    uint32
}

var kernel = syscall.NewLazyDLL("kernel32.dll")

type keyboard struct{ *os.File }

func startConsole(t *testing.T) {
	t.Helper()
	kernel.NewProc("FreeConsole").Call()
	if ok, _, err := kernel.NewProc("AllocConsole").Call(); ok == 0 {
		t.Fatal(err)
	}
}

func openKeyboard(t *testing.T) keyboard {
	t.Helper()
	keys, err := os.OpenFile("CONIN$", os.O_RDWR, 0)
	if err != nil {
		t.Fatal(err)
	}
	if ok, _, err := kernel.NewProc("FlushConsoleInputBuffer").Call(keys.Fd()); ok == 0 {
		t.Fatal(err)
	}
	return keyboard{keys}
}

func (k keyboard) press(t *testing.T, keys []uint16) {
	t.Helper()
	var events []keyEvent
	for _, key := range keys {
		for _, down := range []int32{1, 0} {
			events = append(events, keyEvent{kind: 1, down: down, repeat: 1, character: key})
		}
	}
	var written uint32
	ok, _, err := kernel.NewProc("WriteConsoleInputW").Call(k.Fd(), uintptr(unsafe.Pointer(&events[0])), uintptr(len(events)), uintptr(unsafe.Pointer(&written)))
	if ok == 0 || int(written) != len(events) {
		t.Fatalf("pressed %d of %d keys: %v", written, len(events), err)
	}
}

func TestPlainConsoleBytes(t *testing.T) {
	inGo, inRust := bothPrograms(t, "console", "bytes")
	startConsole(t)
	end := slices.Repeat([]uint16{0x1A, '\r'}, 50)
	read := func(keys keyboard, program string, bytes int) string {
		cmd := exec.Command(program, slices.Repeat([]string{"x"}, bytes-1)...)
		cmd.Stdin = keys.File
		var printed strings.Builder
		cmd.Stderr = &printed
		if err := cmd.Start(); err != nil {
			t.Fatal(err)
		}
		if bytes > 1 {
			keys.press(t, end)
		}
		if err := cmd.Wait(); err != nil {
			t.Fatal(err)
		}
		return printed.String()
	}

	for _, tc := range []struct {
		name    string
		typed   []uint16
		differs bool
	}{
		{"a line", utf16.Encode([]rune("ab\r")), false},
		{"two lines", utf16.Encode([]rune("ab\rba\r")), false},
		{"an empty line", utf16.Encode([]rune("\ra\r")), false},
		{"an accent and an emoji", utf16.Encode([]rune("aé😀b\r")), false},
		{"a zero", []uint16{'a', 0, 'b', '\r'}, false},
		{"Ctrl-Z on its own", []uint16{0x1A, '\r', 'a', 'b', '\r'}, false},
		{"Ctrl-Z before a letter", []uint16{0x1A, 'a', '\r', 'b', '\r'}, false},
		{"Ctrl-Z after a letter", []uint16{'a', 0x1A, 'b', '\r', 'a', '\r'}, true},
		{"half an emoji", []uint16{0xD83D, 'a', '\r'}, false},
		{"the other half", []uint16{0xDE00, 'a', '\r'}, false},
		{"half an emoji and a whole one", []uint16{0xD83D, 0xD83D, 0xDE00, 'a', '\r'}, false},
		{"half an emoji before Ctrl-Z", []uint16{0xD83D, 0x1A, 'a', '\r'}, true},
	} {
		run := func(program string) string {
			keys := openKeyboard(t)
			defer keys.Close()
			keys.press(t, tc.typed)
			return read(keys, program, 14)
		}
		if want, got := run(inGo), run(inRust); (got != want) != tc.differs {
			t.Errorf("%s: read %s, and in Go %s", tc.name, got, want)
		}
	}

	rest := func(program string) string {
		keys := openKeyboard(t)
		defer keys.Close()
		keys.press(t, utf16.Encode([]rune("ab\rba\r")))
		return read(keys, program, 1) + read(keys, program, 3)
	}
	if want, got := rest(inGo), rest(inRust); want != "97 \n98 13 10 \n" || got != "97 \n98 97 13 \n" {
		t.Errorf("a second program read %s, and in Go %s", got, want)
	}
}

type typedKeys struct {
	name  string
	typed []uint16
}

func compareTyped(t *testing.T, program string, typed []typedKeys) {
	t.Helper()
	inGo, inRust := bothPrograms(t, "input", program)
	startConsole(t)
	end := slices.Repeat([]uint16{0x1A, '\r'}, 20)
	for _, tc := range typed {
		run := func(program string) string {
			keys := openKeyboard(t)
			defer keys.Close()
			keys.press(t, slices.Concat(tc.typed, end))
			cmd := exec.Command(program)
			cmd.Stdin = keys.File
			printed, err := cmd.CombinedOutput()
			if err != nil {
				t.Fatal(err)
			}
			return string(printed)
		}
		if want, got := run(inGo), run(inRust); got != want {
			t.Errorf("%s: printed %q, and in Go %q", tc.name, got, want)
		}
	}
}

func TestPlainConsoleLines(t *testing.T) {
	compareTyped(t, "lines_until", []typedKeys{
		{"nothing", nil},
		{"a line", utf16.Encode([]rune("ab\r"))},
		{"several lines", utf16.Encode([]rune("ab\r\rcde\r"))},
		{"lines after the last one read", utf16.Encode([]rune("ab\rstop\rrest\r"))},
		{"an accent and an emoji", utf16.Encode([]rune("aé😀b\r"))},
		{"a long line", utf16.Encode([]rune(strings.Repeat("é", 200) + "\r"))},
	})
}

func TestPlainConsoleAnswers(t *testing.T) {
	compareTyped(t, "typed_lines", []typedKeys{
		{"nothing", nil},
		{"every answer", utf16.Encode([]rune("a\r12\r-3\rb\rstop\rc\r\r"))},
		{"an answer that is asked for again", utf16.Encode([]rune("\rx\r\r7\r8\r\r90\r"))},
		{"Ctrl-Z between answers", []uint16{'a', '\r', 0x1A, '\r', '5', '\r', '6', '\r'}},
		{"an accent and an emoji", utf16.Encode([]rune("aé😀\r1\r2\r\ré0\r"))},
		{"a long line", utf16.Encode([]rune("a" + strings.Repeat("é", 200) + "\r1\r2\r"))},
	})
}
