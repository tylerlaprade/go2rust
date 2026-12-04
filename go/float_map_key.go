package main

import (
	"go/ast"
	"go/types"
	"strings"
)

// A map keyed by float64 or float32 is a BTreeMap keyed by GoFloatKey,
// since a float has no Ord (#635). GoFloatKey orders its value by
// total_cmp after -0 is made +0, so the two zeros are one key, as Go
// compares them. Every NaN key is a key of its own, as NaN != NaN makes it
// in Go: m[NaN] = v adds an entry each time and no lookup finds one. fmt
// prints NaN keys first, and GoFloatKey orders them first.

// isFloatMapKeyType reports whether t, a map's key type, is float64 or
// float32, which the map keys by GoFloatKey.
func isFloatMapKeyType(t types.Type) bool {
	if t == nil {
		return false
	}
	basic, ok := types.Unalias(t).(*types.Basic)
	return ok && (basic.Kind() == types.Float64 || basic.Kind() == types.Float32)
}

// floatMapKeyRustType is the Rust type of the keys of a map keyed by t.
func floatMapKeyRustType(t types.Type) string {
	NeedGoFloatKey()
	return "GoFloatKey<" + goTypesTypeToRust(types.Unalias(t)) + ">"
}

// NeedGoFloatKey marks that the program has a map keyed by a float.
func NeedGoFloatKey() {
	NeedGoFloatString()
	if helpers := activeHelperTracker(); helpers != nil {
		helpers.needsGoFloatKey = true
	}
}

// writeFloatMapKey writes the GoFloatKey of key for a map keyed by
// keyType: GoFloatKey::new for a key that goes into the map, which numbers
// a NaN, and GoFloatKey::lookup for one that only looks, which no NaN key
// in the map equals.
func writeFloatMapKey(out *strings.Builder, key ast.Expr, keyType types.Type, ctor string) {
	NeedGoFloatKey()
	out.WriteString("GoFloatKey::<")
	out.WriteString(goTypesTypeToRust(types.Unalias(keyType)))
	out.WriteString(">::")
	out.WriteString(ctor)
	out.WriteString("(")
	if !writeMapKeyForExpectedType(out, key, keyType) && !writeOwnedMapKeyExpression(out, key) && !writeFieldMapKeyValue(out, key) {
		TranspileExpression(out, key)
	}
	out.WriteString(")")
}

func generateGoFloatKey(out *strings.Builder) {
	visibility := ""
	if generatingPublicHelpers {
		visibility = "pub "
	}
	out.WriteString(strings.ReplaceAll(`
/// The key of a map keyed by a float: its value, with -0 made +0, and for
/// a NaN a number of its own, since no NaN equals another.
#[derive(Clone, Copy)]
%VIS%struct GoFloatKey<T>(pub T, pub u64);

%VIS%trait GoFloatKeyValue: Copy {
    fn go_is_nan(self) -> bool;
    fn go_key_value(self) -> Self;
    fn go_key_cmp(self, other: Self) -> std::cmp::Ordering;
    fn go_key_string(self) -> String;
}

impl GoFloatKeyValue for f64 {
    fn go_is_nan(self) -> bool { self.is_nan() }
    fn go_key_value(self) -> Self { if self == 0.0 { 0.0 } else { self } }
    fn go_key_cmp(self, other: Self) -> std::cmp::Ordering { self.total_cmp(&other) }
    fn go_key_string(self) -> String { go_float_string(self, false) }
}

impl GoFloatKeyValue for f32 {
    fn go_is_nan(self) -> bool { self.is_nan() }
    fn go_key_value(self) -> Self { if self == 0.0 { 0.0 } else { self } }
    fn go_key_cmp(self, other: Self) -> std::cmp::Ordering { self.total_cmp(&other) }
    fn go_key_string(self) -> String { go_float_string(self as f64, true) }
}

%VIS%fn go_float_key_nan_number() -> u64 {
    static __GO_FLOAT_KEY_NAN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    __GO_FLOAT_KEY_NAN.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

#[allow(dead_code)]
impl<T: GoFloatKeyValue> GoFloatKey<T> {
    /// The key a value goes into the map under.
    %VIS%fn new(__value: T) -> Self {
        if __value.go_is_nan() {
            return GoFloatKey(__value, go_float_key_nan_number());
        }
        GoFloatKey(__value.go_key_value(), 0)
    }

    /// The key a lookup or a delete looks for: a NaN finds nothing.
    %VIS%fn lookup(__value: T) -> Self {
        if __value.go_is_nan() {
            return GoFloatKey(__value, u64::MAX);
        }
        GoFloatKey(__value.go_key_value(), 0)
    }
}

impl<T: GoFloatKeyValue> PartialEq for GoFloatKey<T> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == std::cmp::Ordering::Equal
    }
}

impl<T: GoFloatKeyValue> Eq for GoFloatKey<T> {}

impl<T: GoFloatKeyValue> PartialOrd for GoFloatKey<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<T: GoFloatKeyValue> Ord for GoFloatKey<T> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self.0.go_is_nan(), other.0.go_is_nan()) {
            (true, true) => self.1.cmp(&other.1),
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            (false, false) => self.0.go_key_cmp(other.0),
        }
    }
}

impl<T: GoFloatKeyValue> std::fmt::Display for GoFloatKey<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0.go_key_string())
    }
}

impl<T: GoFloatKeyValue + std::fmt::Debug> std::fmt::Debug for GoFloatKey<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}
`, "%VIS%", visibility))
}
