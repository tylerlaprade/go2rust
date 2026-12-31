package plain

import (
	"strings"
	"testing"
)

func TestAContinueTakesTheStepItself(t *testing.T) {
	for from, to := range map[string]string{
		`while a < b { 'body_1: { if c { break 'body_1; } f(a); } a += 1; }`:                                                      `while a < b { if c { a += 1; continue; } f(a); a += 1; }`,
		`for a in b { 'body_1: { if c { break 'body_1; } f(a); } }`:                                                               `for a in b { if c { continue; } f(a); }`,
		`while a < b { 'body_1: { for d in b { if c { break 'body_1; } } f(a); } a -= 2; }`:                                       `'loop_1: while a < b { for d in b { if c { a -= 2; continue 'loop_1; } } f(a); a -= 2; }`,
		`'x: while a < b { 'x_body: { while c { if c { break 'x_body; } break 'x; } f(a); } a += STEP; }`:                         `'x: while a < b { while c { if c { a += STEP; continue 'x; } break 'x; } f(a); a += STEP; }`,
		`'loop_1: while a < b { if c { break 'loop_1; } a += 1; }`:                                                                `while a < b { if c { break; } a += 1; }`,
		`'loop_1: while a < b { 'switch_2: { if c { break 'loop_1; } break 'switch_2; } a += 1; }`:                                `'loop_1: while a < b { 'switch_2: { if c { break 'loop_1; } break 'switch_2; } a += 1; }`,
		`while a < b { 'body_1: { let a = c; if a { break 'body_1; } f(a); } a += 1; }`:                                           `while a < b { 'body_1: { let a = c; if a { break 'body_1; } f(a); } a += 1; }`,
		`while a < b { 'body_1: { for (d, a) in b { if a { break 'body_1; } } } a += 1; }`:                                        `while a < b { 'body_1: { for (d, a) in b { if a { break 'body_1; } } } a += 1; }`,
		`while a < b { 'body_1: { if c { break 'body_1; } f(a); } a += g(); }`:                                                    `while a < b { 'body_1: { if c { break 'body_1; } f(a); } a += g(); }`,
		`while a < b { 'body_1: { if c { break 'body_1; } f(a); } a.set(a.get() + 1); }`:                                          `while a < b { 'body_1: { if c { break 'body_1; } f(a); } a.set(a.get() + 1); }`,
		`while a < b { 'body_1: { if c { break 'body_1; } else { break 'body_1; } } a += 1; }`:                                    `while a < b { if c { a += 1; continue; } else { a += 1; continue; } }`,
		`while a < b { 'body_1: { while c { 'body_2: { if c { break 'body_1; } break 'body_2; } d += 1; } } a += 1; }`:            `'loop_1: while a < b { while c { if c { a += 1; continue 'loop_1; } d += 1; continue; } a += 1; }`,
		`while a < b { 'body_1: { while c { 'body_2: { let d = b; if c { break 'body_1; } break 'body_2; } d += 1; } } a += 1; }`: `'loop_1: while a < b { while c { 'body_2: { let d = b; if c { a += 1; continue 'loop_1; } break 'body_2; } d += 1; } a += 1; }`,
	} {
		list, _ := parse(from)
		var got strings.Builder
		write(&got, withoutSpareLabels(withoutLabeledBodies(list)))
		if strings.Join(strings.Fields(got.String()), "") != strings.Join(strings.Fields(to), "") {
			t.Errorf("from %s\n got %s\nwant %s", from, got.String(), to)
		}
	}
}
