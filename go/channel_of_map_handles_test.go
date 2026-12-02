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
	if !strings.Contains(body, "GoChannel::<Rc<RefCell<Option<BTreeMap<") && !strings.Contains(body, "GoChannel::<Arc<GoCell<Option<BTreeMap<") {
		t.Fatalf("the channel's elements should be the maps' handles:\n%s", body)
	}
	for _, want := range []string{
		"let __send_chan = &ch; let __send_value = m.clone(); __send_chan.send(__send_value);",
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

// m, ok = <-ch into a package-level map sets it through the global's set,
// and a defined map type's variable takes the handle in its newtype
// (#346).
func TestCommaOkMapReceiveIntoGlobalAndDefinedMap(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

type Counts map[string]int

var global map[string]int

func main() {
	ch := make(chan map[string]int, 2)
	var ok bool
	global, ok = <-ch
	var c Counts
	c, ok = <-ch
	_, _ = c, ok
}
`)
	body := rust[strings.Index(rust, "fn main()"):]
	for _, want := range []string{
		"Some(__received) => { { let new_val = __received; global.set(new_val); }",
		"= Some(Counts(__received));",
	} {
		if !strings.Contains(body, want) {
			t.Fatalf("missing %q:\n%s", want, body)
		}
	}
}

// *p, ok = <-ch for p a *map[K]V gives the map p points to the received
// map, and a closed channel makes it nil, rather than rebinding p (#346).
func TestCommaOkMapReceiveThroughMapPointer(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func main() {
	ch := make(chan map[string]int, 1)
	var m map[string]int
	p := &m
	var ok bool
	*p, ok = <-ch
	_ = ok
}
`)
	body := rust[strings.Index(rust, "fn main()"):]
	if strings.Contains(body, "{ p = __received;") || !strings.Contains(body, "let __cloned_val = { let __guard = __received") {
		t.Fatalf("the map p points to should take the received map:\n%s", body)
	}
}

// A received map passed to a parameter, or stored in a field, of a defined
// map type goes in the newtype, in the target's cell (#346).
func TestReceivedMapForDefinedMapParameterAndField(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

type M map[int]int

type T struct{}

func (T) take(m M) int { return len(m) }

func main() {
	ch := make(chan map[int]int, 2)
	var t T
	_ = t.take(<-ch)
	s := struct{ V M }{V: <-ch}
	_ = s
}
`)
	body := rust[strings.Index(rust, "fn main()"):]
	for _, want := range []string{
		// The argument receives, so it is evaluated before the receiver.
		"let __method_args = (Rc::new(RefCell::new(Some(M(ch.recv().unwrap_or_default())))),);",
		"v: Rc::new(RefCell::new(Some(M(ch.recv().unwrap_or_default()))))",
	} {
		if !strings.Contains(body, want) {
			t.Fatalf("missing %q:\n%s", want, body)
		}
	}
}

// s[i], ok = <-ch and m[k], ok = <-ch store the received map's handle in
// the collection's slot, through a typed temporary (#346).
func TestCommaOkMapReceiveIntoIndexedSlots(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

func main() {
	ch := make(chan map[string]int, 2)
	maps := []map[string]int{nil}
	mm := map[string]map[string]int{}
	var ok bool
	maps[0], ok = <-ch
	mm["k"], ok = <-ch
	_ = ok
}
`)
	body := rust[strings.Index(rust, "fn main()"):]
	if strings.Contains(body, "].clone() = __received") || strings.Count(body, "let __recv_map = __received;") != 2 {
		t.Fatalf("each slot should take the received map through a temporary:\n%s", body)
	}
}

// TestCommaOkReceiveTargetOperandsKeepGoOrder checks that a comma-ok receive
// stages a type assertion in its target, which copies its value, before the
// receive's call, and that of a literal in its target only the call runs
// first: the literal reads s after the receive, as Go does.
func TestCommaOkReceiveTargetOperandsKeepGoOrder(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

var v any = 0

func at() int { return 0 }

func g() chan map[string]int { return make(chan map[string]int, 1) }

var s []map[string]int

func other() []map[string]int { return nil }

func main() {
	maps := make([]map[string]int, 2)
	var ok bool
	maps[v.(int)+at()], ok = <-g()
	[2][]map[string]int{s, other()}[at()][0], ok = <-g()
	_ = ok
}
`)
	body := rust[strings.Index(rust, "fn main()"):]
	assertion := strings.Index(body, "downcast_ref::<i64>")
	firstReceive := strings.Index(body, "g().recv()")
	if assertion < 0 || firstReceive < 0 || assertion > firstReceive {
		t.Fatalf("v.(int) should be staged before the receive:\n%s", body)
	}
	second := body[firstReceive+len("g().recv()"):]
	secondReceive := strings.Index(second, "g().recv()")
	literal := strings.Index(second, "Some([")
	if !strings.Contains(second[:max(secondReceive, 0)], "= other();") || literal < secondReceive {
		t.Fatalf("only other() should run before the receive; the literal is built after it:\n%s", second)
	}
}
