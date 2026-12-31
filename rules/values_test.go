package rules

import "testing"

func TestTextShowsCharactersThatCannotBeSeen(t *testing.T) {
	for _, c := range []struct{ name, text, literal, comment string }{
		{"text-direction characters", "\u202a\u202b\u202c\u202d\u202e\u2066\u2067\u2068\u2069", `"\u{202a}\u{202b}\u{202c}\u{202d}\u{202e}\u{2066}\u{2067}\u{2068}\u{2069}"`, `\u{202a}\u{202b}\u{202c}\u{202d}\u{202e}\u{2066}\u{2067}\u{2068}\u{2069}`},
		{"their neighbors", "\u2029\u202f\u2065\u206a", "\"\u2029\u202f\u2065\u206a\"", "\u2029\u202f\u2065\u206a"},
		{"characters with no width", "a\u200b\u00ad\u2060b", `"a\u{200b}\u{ad}\u{2060}b"`, "a\u200b\u00ad\u2060b"},
		{"text in two directions", "שלום 👩‍🚀", `"שלום 👩‍🚀"`, "שלום 👩‍🚀"},
	} {
		if got := TextLiteral(c.text); got != c.literal {
			t.Errorf("%s: the literal is %+q, not %+q", c.name, got, c.literal)
		}
		if got := CommentText(c.text); got != c.comment {
			t.Errorf("%s: the comment is %+q, not %+q", c.name, got, c.comment)
		}
	}
}
