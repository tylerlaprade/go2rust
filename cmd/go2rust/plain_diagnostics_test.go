package main

import (
	"regexp"
	"slices"
	"strings"
	"syscall"
	"testing"
)

func TestPlainDiagnosticFields(t *testing.T) {
	const want = "saving: open missing: no such file or directory!\n"
	if !samePlainOutput("open failed: open missing: no such file or directory", "open failed: No such file or directory (os error 2)") || samePlainOutput("open failed: open missing: no such file or directory", "No such file or directory (os error 2)") {
		t.Fatal("application context must survive")
	}
	for got, same := range map[string]bool{
		"saving: No such file or directory (os error 2)!\n": true,
		"saving: !\n": false,
		"No such file or directory (os error 2)!\n":              false,
		"saving: No such file or directory (os error 2)\n":       false,
		"saving: No such file or directory (os error 2)!\nextra": false,
		"saving: \n!\n": false,
		"saving: changed No such file or directory (os error 2)!\n": false,
	} {
		if samePlainOutput(want, got) != same {
			t.Errorf("unexpected comparison for %q", got)
		}
	}
}

const goNumberMessage = (`strconv.Atoi: parsing "(?:[^"\\\n]|\\.)*": (?:invalid syntax|value out of range)`)
const rustNumberMessage = (`invalid digit found in string|cannot parse integer from empty string|number too (?:large|small) to fit in target type`)

var goFileMessage, rustFileMessage = fileMessages()

func fileMessages() (*regexp.Regexp, *regexp.Regexp) {
	reasons := []string{"no such file or directory", "invalid argument", "is a directory", "not a directory", "file already exists", "permission denied"}
	for code := 1; code < 300; code++ {
		reason := syscall.Errno(code).Error()
		if !strings.HasPrefix(reason, "errno ") && !strings.HasPrefix(reason, "winapi error ") && !strings.ContainsAny(reason, "\r\n") && reason != "" {
			reasons = append(reasons, reason)
		}
	}
	for i, reason := range reasons {
		reasons[i] = regexp.QuoteMeta(reason)
	}
	pattern := "(?i:" + strings.Join(reasons, "|") + ")"
	goText := regexp.MustCompile(goNumberMessage + "|" + `(?:open|mkdir|remove|read|write|stat|lstat|GetFileAttributesEx|CreateFile|CreateDirectory|DeleteFile|RemoveDirectory) (?:[^:\r\n]|:[^ \r\n])*?: ` + pattern)
	rustText := regexp.MustCompile(rustNumberMessage + "|" + pattern + ` \(os error [0-9]+\)|file name contained an unexpected NUL byte|path contains a nul byte`)
	return goText, rustText
}

func samePlainOutput(want, got string) bool {
	if want == got {
		return true
	}
	return slices.Equal(goFileMessage.Split(want, -1), rustFileMessage.Split(got, -1))
}
