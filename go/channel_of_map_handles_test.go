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
