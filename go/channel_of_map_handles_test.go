package main

import (
	"strings"
	"testing"
)

// A channel of maps carries the maps' handles: a send gives the map's
// handle, a receive takes it, and a closed channel gives a nil map's
// (#346).
func TestChannelOfMapsCarriesTheMapsHandles(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func main() {
	ch := make(chan map[string]int, 2)
	m := map[string]int{"a": 1}
	ch <- m
	r := <-ch
	r["b"] = 2
	ch <- nil
	close(ch)
	z, ok := <-ch
	_, _ = z, ok
}
`)
	body := rust[strings.Index(rust, "fn main()"):]
	if !strings.Contains(body, "GoChannel::<Rc<RefCell<Option<BTreeMap<") && !strings.Contains(body, "GoChannel::<Arc<Mutex<Option<BTreeMap<") {
		t.Fatalf("the channel's elements should be the maps' handles:\n%s", body)
	}
	for _, want := range []string{
		"ch.send(m.clone());",
		"let mut r = ch.recv().unwrap_or_default();",
		"Some(v) => (v, ",
		"None => (Default::default(), ",
	} {
		if !strings.Contains(body, want) {
			t.Fatalf("missing %q:\n%s", want, body)
		}
	}
	if strings.Contains(body, "Some(ch.recv()") || strings.Contains(body, ".as_ref().cloned().unwrap_or_default() })") {
		t.Fatalf("a map should cross the channel as its handle:\n%s", body)
	}
}

// var m = <-ch, typed or not, takes the received map's handle, and a
// defined map type's variable holds it in its newtype (#346).
func TestVarDeclarationTakesTheReceivedMapHandle(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

type Counts map[string]int

func main() {
	ch := make(chan map[string]int, 3)
	var typed map[string]int = <-ch
	var inferred = <-ch
	var c Counts = <-ch
	_, _, _ = typed, inferred, c
}
`)
	body := rust[strings.Index(rust, "fn main()"):]
	for _, want := range []string{
		"= ch.recv().unwrap_or_default();\n    let mut inferred = ch.recv().unwrap_or_default();",
		"Counts(ch.recv().unwrap_or_default())",
	} {
		if !strings.Contains(body, want) {
			t.Fatalf("missing %q:\n%s", want, body)
		}
	}
	if strings.Contains(body, "Some(ch.recv()") {
		t.Fatalf("a received map should not be wrapped again:\n%s", body)
	}
}
