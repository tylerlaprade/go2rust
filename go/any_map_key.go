package main

import (
	"go/ast"
	"go/types"
	"slices"
	"strconv"
	"strings"
)

// A map keyed by an interface with no methods, map[any]V, keys its entries
// by the value the interface holds: m[1] and m[k] with k an any holding 1
// are one entry, as Go hashes the dynamic type and value (#440). GoAnyKey
// holds a copy of that value, or nothing for the nil interface, and orders
// keys first by their dynamic type and then by value, which a BTreeMap needs.

// NeedGoAnyKey marks that the program has a map keyed by any.
func NeedGoAnyKey() {
	NeedAnyClone()
	NeedFormatAny()
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoAnyKey = true
		if len(helpers.anyChanTypes) > 0 {
			NeedGoChannelIdentity()
		}
	}
}

// registerAnyChanKeyType records a channel type the program boxes into an
// interface: a map[any] key orders channels by their identity, every nil
// channel of a type one key, which go_identity gives.
func registerAnyChanKeyType(typ types.Type) {
	if typ == nil {
		return
	}
	// A defined channel type, type C chan int, is a channel too.
	if _, isChan := types.Unalias(typ).Underlying().(*types.Chan); !isChan || typeMentionsTypeParam(typ) {
		return
	}
	helpers := activeHelperTracker()
	if helpers == nil {
		return
	}
	if helpers.anyChanTypes == nil {
		helpers.anyChanTypes = make(map[string]bool)
	}
	helpers.anyChanTypes[goTypesTypeToRust(typ)] = true
	if helpers.needsGoAnyKey {
		NeedGoChannelIdentity()
	}
}

// writeAnyMapKey writes the GoAnyKey for key, an operand of a map[any]V
// index, insert, delete or literal: the nil interface's key for nil, and
// otherwise the key of the interface value key converts to, which takes a
// copy of the value an interface variable holds.
func writeAnyMapKey(out *strings.Builder, key ast.Expr) {
	writeAnyMapKeyFor(out, key, "false")
}

func writeAnyMapLookupKey(out *strings.Builder, key ast.Expr) {
	mapIsEmpty := "false"
	if strings.HasSuffix(out.String(), "|__map| __map.get(") {
		mapIsEmpty = "__map.is_empty()"
	}
	out.WriteString("&")
	writeAnyMapKeyFor(out, key, mapIsEmpty)
}

func writeAnyMapKeyFor(out *strings.Builder, key ast.Expr, mapIsEmpty string) {
	NeedGoAnyKey()
	if isNilIdentExpr(key) {
		out.WriteString("GoAnyKey(None, 0)")
		return
	}
	writeCell := func() {
		if !writeEmptyInterfaceHandleClone(out, key) {
			WriteWrapperPrefix(out)
			writeInterfaceBoxedValue(out, key)
			WriteWrapperSuffix(out)
		}
	}
	if typeInfo := GetTypeInfo(); typeInfo != nil {
		if typ := typeInfo.GetType(key); typ != nil && !types.IsInterface(typ) && !types.Comparable(typ) {
			// m[[]int{1}] panics as Go's hash of the slice does, whether
			// or not the map has a key it would be compared with, after
			// the key is evaluated, as m[key()] runs key() first.
			name, ok := goStaticTypeName(typ)
			if !ok {
				name = types.TypeString(typ, func(pkg *types.Package) string { return pkg.Name() })
			}
			out.WriteString("{ let _ = ")
			writeCell()
			// A function that returns a GoAnyKey panics for it, so the
			// block doesn't diverge, which a closure's return type would
			// take on.
			out.WriteString("; GoAnyKey::unhashable(" + mapIsEmpty + ", " + strconv.Quote(name) + ") }")
			return
		}
		if typ := typeInfo.GetType(key); typ != nil {
			// m[c] for a channel c: the order compares channel identities.
			registerAnyChanKeyType(typ)
		}
	}
	out.WriteString("GoAnyKey::new(" + mapIsEmpty + ", ")
	writeCell()
	out.WriteString(")")
}

// generateGoAnyKey writes GoAnyKey and go_any_key_cmp, whose arms order
// the basic types and each type eqTypes records the program boxes: a
// pointer by address, with every nil pointer of a type one key, and a
// comparable value with its Ord, as a map key of its type has. A value of
// a type with no order panics, as Go's hash of an unhashable type does.
func generateGoAnyKey(out *strings.Builder, eqTypes map[string]string, unhashable map[string]string, chans map[string]bool, complexKeys bool) {
	TrackImport("Any")
	visibility := ""
	if generatingPublicHelpers {
		visibility = "pub "
	}
	traitObject := "Box<dyn Any>"
	valueRef := "&dyn Any"
	cell := "Rc<RefCell<Option<Box<dyn Any>>>>"
	newCell := "Rc::new(RefCell::new("
	unwrap := "Rc::try_unwrap(__cell) {\n            Ok(__owned) => __owned.into_inner(),"
	read := ".borrow()"
	pointer := "Rc"
	isNone := ".borrow().is_none()"
	if NeedsConcurrentWrapper() {
		traitObject = "Box<dyn Any + Send + Sync>"
		valueRef = "&(dyn Any + Send + Sync)"
		cell = "Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>"
		newCell = "Arc::new(GoCell::new("
		unwrap = "Arc::try_unwrap(__cell) {\n            Ok(__owned) => __owned.into_inner().unwrap(),"
		read = ".lock().unwrap()"
		pointer = "Arc"
		// A pointer's cell can be one the comparison holds locked: a cell
		// that is locked holds a value, as one being compared does.
		isNone = ".try_lock().map_or(false, |__guard| __guard.is_none())"
		TrackImport("Arc")
		TrackImport("Mutex")
	} else {
		TrackImport("Rc")
		TrackImport("RefCell")
	}
	var unhashableArms strings.Builder
	unhashableNames := make([]string, 0, len(unhashable))
	for rustType := range unhashable {
		if _, comparable := eqTypes[rustType]; comparable {
			// A *[]int is the cell a []int's variable is, so the two
			// share a payload type: such a key orders as the pointer,
			// which is a key, rather than panic for it.
			continue
		}
		unhashableNames = append(unhashableNames, rustType)
	}
	slices.Sort(unhashableNames)
	for _, rustType := range unhashableNames {
		trackImportsForAnyPayloadType(rustType)
		unhashableArms.WriteString("    if value.is::<" + rustType + ">() { go_any_key_unhashable(map_is_empty, " + strconv.Quote(unhashable[rustType]) + "); }\n")
	}
	// An array of floats holding a NaN is equal to no key, as a NaN is.
	var nanArrays strings.Builder
	floatArrays := false
	eqNames := make([]string, 0, len(eqTypes))
	for rustType := range eqTypes {
		eqNames = append(eqNames, rustType)
	}
	slices.Sort(eqNames)
	for _, rustType := range eqNames {
		if !rustTypeIsFloatArray(rustType) {
			continue
		}
		floatArrays = true
		nanArrays.WriteString(" || __value.downcast_ref::<" + rustType + ">().map_or(false, |__a| __a.go_key_has_nan())")
	}
	if complexKeys {
		// A complex number with a NaN part is equal to no key either.
		for _, complex := range []string{"num::Complex<f64>", "num::Complex<f32>"} {
			nanArrays.WriteString(" || __value.downcast_ref::<" + complex + ">().map_or(false, |__c| __c.re.is_nan() || __c.im.is_nan())")
		}
	}
	replacer := strings.NewReplacer(
		"%UNHASHABLE%", unhashableArms.String(),
		"%NANARRAYS%", nanArrays.String(),
		"%VIS%", visibility,
		"%BOX%", traitObject,
		"%REF%", valueRef,
		"%CELL%", cell,
		"%NEWCELL%", newCell,
		"%UNWRAP%", unwrap,
		"%READ%", read,
	)
	out.WriteString(replacer.Replace(`
/// A key of a map[any]V: a copy of the value the interface holds, or None
/// for the nil interface. Keys compare and order by dynamic type and value.
/// The second field is 0, but for a NaN, which is equal to no key, not even
/// another NaN: each NaN key gets a number of its own.
%VIS%struct GoAnyKey(pub Option<%BOX%>, pub u64);

#[allow(dead_code)]
impl GoAnyKey {
    /// The key of the interface value cell holds.
    %VIS%fn new(__map_is_empty: bool, __cell: %CELL%) -> Self {
        let __value = match %UNWRAP%
            Err(__shared) => __shared%READ%.as_ref().map(|__value| go_any_clone(__value.as_ref())),
        };
        if let Some(__value) = __value.as_ref() {
            go_any_key_check(__map_is_empty, __value.as_ref());
        }
        let __nan = __value.as_ref().map_or(false, |__value| {
            __value.downcast_ref::<f64>().map_or(false, |__f| __f.is_nan()) || __value.downcast_ref::<f32>().map_or(false, |__f| __f.is_nan())%NANARRAYS%
        });
        if !__nan {
            return GoAnyKey(__value, 0);
        }
        static __GO_ANY_KEY_NAN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        GoAnyKey(__value, __GO_ANY_KEY_NAN.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
    }

    /// Panics as Go does for a key whose type it cannot hash.
    %VIS%fn unhashable(__map_is_empty: bool, __type: &str) -> Self {
        go_any_key_unhashable(__map_is_empty, __type)
    }

    /// The interface value the key holds, in a cell of its own, as a
    /// range over the map gives it.
    %VIS%fn value(&self) -> %CELL% {
        %NEWCELL%self.0.as_ref().map(|__value| go_any_clone(__value.as_ref()))))
    }
}

impl Clone for GoAnyKey {
    fn clone(&self) -> Self {
        GoAnyKey(self.0.as_ref().map(|__value| go_any_clone(__value.as_ref())), self.1)
    }
}

impl PartialEq for GoAnyKey {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == std::cmp::Ordering::Equal
    }
}

impl Eq for GoAnyKey {}

impl PartialOrd for GoAnyKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for GoAnyKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (&self.0, &other.0) {
            (None, None) => std::cmp::Ordering::Equal,
            (None, Some(_)) => std::cmp::Ordering::Less,
            (Some(_), None) => std::cmp::Ordering::Greater,
            (Some(left), Some(right)) => go_any_key_cmp(left.as_ref(), right.as_ref()).then(self.1.cmp(&other.1)),
        }
    }
}

impl std::fmt::Display for GoAnyKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.0 {
            None => write!(f, "<nil>"),
            Some(__value) => write!(f, "{}", format_any(__value.as_ref())),
        }
    }
}

impl std::fmt::Debug for GoAnyKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}

fn go_any_key_unhashable(map_is_empty: bool, name: &str) -> ! {
    if map_is_empty {
        panic!("hash of unhashable type: {}", name)
    }
    panic!("runtime error: hash of unhashable type {}", name)
}

/// Panics as Go does for a key whose dynamic type it cannot hash.
fn go_any_key_check(map_is_empty: bool, value: %REF%) {
%UNHASHABLE%    let _ = (map_is_empty, value);
}

fn go_any_key_cmp(left: %REF%, right: %REF%) -> std::cmp::Ordering {
    if left.type_id() != right.type_id() {
        return left.type_id().cmp(&right.type_id());
    }
`))
	for _, ordered := range []string{"i32", "i64", "i8", "i16", "u32", "u64", "u8", "u16", "usize", "isize", "String", "&'static str", "bool", "char"} {
		out.WriteString("    if let Some(v) = left.downcast_ref::<" + ordered + ">() { return v.cmp(right.downcast_ref::<" + ordered + ">().unwrap()); }\n")
	}
	for _, float := range []string{"f64", "f32"} {
		// -0 and +0 are one key; a NaN orders apart from the numbers, and
		// two NaNs by the numbers GoAnyKey gives them.
		out.WriteString("    if let Some(v) = left.downcast_ref::<" + float + ">() { return v.go_key_cmp(right.downcast_ref::<" + float + ">().unwrap()); }\n")
	}
	if complexKeys {
		// A complex number orders by its real part, then its imaginary
		// part, each as a float key does.
		for _, complex := range []string{"num::Complex<f64>", "num::Complex<f32>"} {
			out.WriteString("    if let Some(v) = left.downcast_ref::<" + complex + ">() { let r = right.downcast_ref::<" + complex + ">().unwrap(); return v.re.go_key_cmp(&r.re).then_with(|| v.im.go_key_cmp(&r.im)); }\n")
		}
	}
	chanNames := make([]string, 0, len(chans))
	for rustType := range chans {
		chanNames = append(chanNames, rustType)
	}
	slices.Sort(chanNames)
	for _, rustType := range chanNames {
		trackImportsForAnyPayloadType(rustType)
		// A channel is equal to itself and to its copies; every nil
		// channel of a type is one key.
		out.WriteString("    if let Some(v) = left.downcast_ref::<" + rustType + ">() { return v.go_identity().cmp(&right.downcast_ref::<" + rustType + ">().unwrap().go_identity()); }\n")
	}
	names := make([]string, 0, len(eqTypes))
	for rustType := range eqTypes {
		names = append(names, rustType)
	}
	slices.Sort(names)
	usesProbe := false
	for _, rustType := range names {
		trackImportsForAnyPayloadType(rustType)
		out.WriteString("    if let Some(v) = left.downcast_ref::<" + rustType + ">() { let r = right.downcast_ref::<" + rustType + ">().unwrap(); return ")
		address := "(" + pointer + "::as_ptr(__p) as *const () as usize)"
		switch kind := eqTypes[rustType]; {
		case rustTypeIsFloatArray(rustType):
			// Element by element, as the floats themselves order.
			out.WriteString("v.go_key_cmp(r)")
		case kind == "pointer":
			// Every nil pointer of a type is one key.
			out.WriteString("{ let __key = |__p: &" + rustType + "| if __p" + isNone + " { 0 } else { " + address + " }; __key(v).cmp(&__key(r)) }")
		case kind == "pointer-address":
			out.WriteString("{ let __key = |__p: &" + rustType + "| " + address + "; __key(v).cmp(&__key(r)) }")
		default:
			out.WriteString("(&&&GoAnyCmpProbe(v, r)).go_any_cmp_probe()")
			usesProbe = true
		}
		out.WriteString("; }\n")
	}
	out.WriteString(`    panic!("runtime error: hash of unhashable type")
}

/// The order of keys that are floats, or arrays of them. -0 and +0 are one
/// key, and a NaN orders before the numbers, as fmt sorts a map's keys to
/// print it; an array orders element by element. This is a total order, so
/// a key holding a NaN is found where the map put it.
trait GoAnyKeyFloats {
    fn go_key_cmp(&self, other: &Self) -> std::cmp::Ordering;
    #[allow(dead_code)]
    fn go_key_has_nan(&self) -> bool;
}

impl GoAnyKeyFloats for f64 {
    fn go_key_cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self.is_nan(), other.is_nan()) {
            (true, true) => std::cmp::Ordering::Equal,
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            (false, false) => self.partial_cmp(other).unwrap(),
        }
    }
    fn go_key_has_nan(&self) -> bool { self.is_nan() }
}

impl GoAnyKeyFloats for f32 {
    fn go_key_cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self.is_nan(), other.is_nan()) {
            (true, true) => std::cmp::Ordering::Equal,
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            (false, false) => self.partial_cmp(other).unwrap(),
        }
    }
    fn go_key_has_nan(&self) -> bool { self.is_nan() }
}
`)
	if floatArrays {
		out.WriteString(`
impl<T: GoAnyKeyFloats, const N: usize> GoAnyKeyFloats for [T; N] {
    fn go_key_cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.iter().zip(other.iter()).map(|(__a, __b)| __a.go_key_cmp(__b)).find(|__o| __o.is_ne()).unwrap_or(std::cmp::Ordering::Equal)
    }
    fn go_key_has_nan(&self) -> bool { self.iter().any(|__v| __v.go_key_has_nan()) }
}
`)
	}
	if usesProbe {
		out.WriteString(`
/// Orders two values of a type by its Ord, or by its PartialOrd when it has
/// none, as a struct with a float field has, or panics for a type with
/// neither. Two values that PartialOrd can't order, as one holding a NaN,
/// order by their text.
/// Method lookup takes the impl on the fewest references first.
struct GoAnyCmpProbe<'a, T>(&'a T, &'a T);

trait GoAnyCmpByOrd {
    fn go_any_cmp_probe(&self) -> std::cmp::Ordering;
}

impl<'a, T: Ord> GoAnyCmpByOrd for &&GoAnyCmpProbe<'a, T> {
    fn go_any_cmp_probe(&self) -> std::cmp::Ordering { self.0.cmp(self.1) }
}

#[allow(dead_code)]
trait GoAnyCmpByPartialOrd {
    fn go_any_cmp_probe(&self) -> std::cmp::Ordering;
}

impl<'a, T: PartialOrd + std::fmt::Debug> GoAnyCmpByPartialOrd for &GoAnyCmpProbe<'a, T> {
    fn go_any_cmp_probe(&self) -> std::cmp::Ordering {
        // A value holding a NaN orders by its text, so it stays apart from
        // one of numbers.
        self.0.partial_cmp(self.1).unwrap_or_else(|| format!("{:?}", self.0).cmp(&format!("{:?}", self.1)))
    }
}

#[allow(dead_code)]
trait GoAnyCmpUnordered {
    fn go_any_cmp_probe(&self) -> std::cmp::Ordering;
}

impl<'a, T> GoAnyCmpUnordered for GoAnyCmpProbe<'a, T> {
    fn go_any_cmp_probe(&self) -> std::cmp::Ordering { panic!("runtime error: hash of unhashable type") }
}
`)
	}
}

// rustTypeIsFloatArray reports whether rustType is an array of floats, or of
// arrays of them, [f64; 2] or [[f32; 2]; 3].
func rustTypeIsFloatArray(rustType string) bool {
	inner := strings.TrimLeft(rustType, "[")
	return inner != rustType && (strings.HasPrefix(inner, "f64;") || strings.HasPrefix(inner, "f32;"))
}
