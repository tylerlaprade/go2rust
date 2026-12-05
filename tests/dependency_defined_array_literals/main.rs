#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::cell::{RefCell};
use std::cmp::Ord;
use std::collections::BTreeMap;
use std::fmt::{Display, Formatter};
use std::rc::{Rc};

fn format_map<K: Display + Ord + Clone, V>(map: &Rc<RefCell<Option<BTreeMap<K, Rc<RefCell<Option<V>>>>>>>) -> String
where
    V: Display + Clone,
{
    format_map_nil(map, "<nil>")
}

// format_map_nil prints a value the map holds no value for as __nil_text:
// [] for a nil slice, as Go prints one.
fn format_map_nil<K: Display + Ord + Clone, V>(map: &Rc<RefCell<Option<BTreeMap<K, Rc<RefCell<Option<V>>>>>>>, __nil_text: &str) -> String
where
    V: Display + Clone,
{
    // The entries are copied out first, in key order, so a value's String
    // method that reads this map does not wait on the lock printing holds.
    let items: Option<Vec<(K, Rc<RefCell<Option<V>>>)>> = { let guard = map.borrow(); guard.as_ref().map(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect()) };
    if let Some(items) = items {
        let formatted: Vec<String> = items
            .iter()
            .map(|(k, v)| {
                // The value is copied out too, so its String method may
                // read its own entry.
                let value = { let v_guard = v.borrow(); v_guard.clone() };
                if let Some(ref val) = value {
                    format!("{}:{}", go_display_value(k), go_display_value(val))
                } else {
                    format!("{}:{}", go_display_value(k), __nil_text)
                }
            })
            .collect();

        format!("map[{}]", formatted.join(" "))
    } else {
        "map[]".to_string()
    }
}
fn format_slice<T, C>(slice: &Rc<RefCell<Option<C>>>) -> String
where
    C: AsRef<[T]>,
    T: Display,
{
    let guard = slice.borrow();
    if let Some(ref s) = *guard {
        let formatted: Vec<String> = s.as_ref().iter().map(|v| go_display_value(v)).collect();
        format!("[{}]", formatted.join(" "))
    } else {
        "[]".to_string()
    }
}

fn format_slice_values<T>(slice: &[T]) -> String
where
    T: Display,
{
    let formatted: Vec<String> = slice.iter().map(|v| go_display_value(v)).collect();
    format!("[{}]", formatted.join(" "))
}

fn format_slice_wrapped<T, C>(slice: &Rc<RefCell<Option<C>>>) -> String
where
    C: AsRef<[Rc<RefCell<Option<T>>>]>,
    T: Display,
{
    let guard = slice.borrow();
    if let Some(ref s) = *guard {
        let formatted: Vec<String> = s.as_ref().iter().map(|v| {
            let inner = v.borrow();
            match inner.as_ref() {
                Some(value) => format!("&{}", value),
                None => "<nil>".to_string(),
            }
        }).collect();
        format!("[{}]", formatted.join(" "))
    } else {
        "[]".to_string()
    }
}

fn go_install_panic_exit() {
    // Go lets a program call main again; the hook goes in once, so a
    // later call keeps the hook that go_silence_panic_hook wrapped around it.
    static __GO_PANIC_EXIT: std::sync::Once = std::sync::Once::new();
    __GO_PANIC_EXIT.call_once(|| {
        std::panic::set_hook(Box::new(|__info| {
            let __text = go_panic_payload_text(__info.payload());
            {
                use std::io::Write;
                std::io::stdout().flush().ok();
            }
            eprintln!("panic: {}", __text);
            std::process::exit(2);
        }));
    });
}

fn go_panic_payload_text(__payload: &dyn Any) -> String {
    if let Some(__text) = __payload.downcast_ref::<&'static str>() {
        return go_runtime_error_text(__text.to_string());
    }
    if let Some(__text) = __payload.downcast_ref::<String>() {
        return go_runtime_error_text_of_string(__text.clone());
    }
    String::from(GO_UNPRINTABLE_PANIC_VALUE)
}

const GO_UNPRINTABLE_PANIC_VALUE: &str = "(unprintable panic value)";

fn go_runtime_error_text(__text: String) -> String {
    if __text == "attempt to divide by zero" || __text == "attempt to calculate the remainder with a divisor of zero" {
        return "runtime error: integer divide by zero".to_string();
    }
    if let Some(__rest) = __text.strip_prefix("index out of bounds: the len is ") {
        if let Some((__len, __index)) = __rest.split_once(" but the index is ") {
            return format!("runtime error: index out of range [{}] with length {}", __index, __len);
        }
    }
    // A nil pointer's cell is empty, so reading through it unwraps None.
    if __text == "called `Option::unwrap()` on a `None` value" || __text == "nil pointer dereference" || __text == "invalid memory address or nil pointer dereference" {
        return "runtime error: invalid memory address or nil pointer dereference".to_string();
    }
    __text
}

fn go_runtime_error_text_of_string(__text: String) -> String {
    // panic(s) in Go raises a String, and so does a runtime error whose text
    // Rust formats: an index out of range, or a nil pointer read through
    // expect(). The constant runtime errors arrive as a &'static str, so a
    // Go string that reads like one keeps its text.
    if __text.starts_with("index out of bounds: ") || __text == "nil pointer dereference" || __text == "invalid memory address or nil pointer dereference" {
        return go_runtime_error_text(__text);
    }
    __text
}

fn go_float_string(__value: f64, __single: bool) -> String {
    // The names are prefixed: this helper is at the crate root, where a Go
    // package variable of the same name would be a static it cannot shadow.
    if __value.is_nan() {
        return "NaN".to_string();
    }
    if __value.is_infinite() {
        return if __value < 0.0 { "-Inf".to_string() } else { "+Inf".to_string() };
    }
    let __sign = if __value.is_sign_negative() { "-" } else { "" };
    let __shortest = if __single { format!("{:e}", __value.abs() as f32) } else { format!("{:e}", __value.abs()) };
    let (__mantissa, __exponent_text) = __shortest.split_once('e').unwrap();
    let __digits: String = __mantissa.chars().filter(|__c| __c.is_ascii_digit()).collect();
    let __exponent: i32 = __exponent_text.parse().unwrap();
    if __exponent < -4 || __exponent >= 6 {
        let mut __text = String::from(__sign);
        __text.push_str(&__digits[..1]);
        if __digits.len() > 1 {
            __text.push('.');
            __text.push_str(&__digits[1..]);
        }
        __text.push('e');
        __text.push(if __exponent < 0 { '-' } else { '+' });
        __text.push_str(&format!("{:02}", __exponent.abs()));
        return __text;
    }
    if __exponent < 0 {
        return format!("{}0.{}{}", __sign, "0".repeat((-__exponent - 1) as usize), __digits);
    }
    let __whole = (__exponent + 1) as usize;
    if __digits.len() <= __whole {
        return format!("{}{}{}", __sign, __digits, "0".repeat(__whole - __digits.len()));
    }
    format!("{}{}.{}", __sign, &__digits[..__whole], &__digits[__whole..])
}

// A value inside a slice or a map prints as fmt prints it: a float through
// go_float_string, anything else through its Display. The element type may
// borrow, so it is recognized by name rather than by TypeId.
fn go_display_value<T: Display>(__value: &T) -> String {
    let __name = std::any::type_name::<T>();
    if __name == "f64" {
        // T is f64.
        return go_float_string(unsafe { *(__value as *const T as *const f64) }, false);
    }
    if __name == "f32" {
        // T is f32.
        return go_float_string(unsafe { *(__value as *const T as *const f32) } as f64, true);
    }
    __value.to_string()
}

#[derive(Debug, Clone)]
pub struct corners(pub Rc<RefCell<Option<[i64; 2]>>>);

impl Default for corners {
    fn default() -> Self {
        corners(Rc::new(RefCell::new(Some(std::array::from_fn(|_| 0)))))
    }
}

impl corners {
    pub fn __go_value_clone(&self) -> Self {
        corners(Rc::new(RefCell::new(self.0.borrow().as_ref().map(|__go_array| __go_array.clone()))))
    }
}

impl PartialEq for corners {
    fn eq(&self, other: &Self) -> bool {
        let __left = self.0.borrow().clone();
        let __right = other.0.borrow().clone();
        __left == __right
    }
}

impl Display for corners {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        write!(f, "{}", format_slice(&self.0))
    }
}


pub fn origin() -> Rc<RefCell<Option<corners>>> {
    Rc::new(RefCell::new(Some(corners(Rc::new(RefCell::new(Some([0i64, 0i64])))))))
}

fn main() {
    go_install_panic_exit();
    ::example_com_deparraylit_dep::__go_init_all();

    let mut g = Rc::new(RefCell::new(Some(example_com_deparraylit_dep::r#mod::Grid(Rc::new(RefCell::new(Some([[1i64, 2i64], [3i64, 4i64]])))))));
    let mut z: Rc<RefCell<Option<example_com_deparraylit_dep::r#mod::Grid>>> = Rc::new(RefCell::new(Some(example_com_deparraylit_dep::r#mod::Grid(Rc::new(RefCell::new(Some(std::array::from_fn(|_| std::array::from_fn::<_, 2, _>(|_| 0)))))))));
    let mut r = Rc::new(RefCell::new(Some(example_com_deparraylit_dep::r#mod::Row(Rc::new(RefCell::new(Some([1i64, 2i64, 3i64])))))));
    println!("{} {} {} {} {}", format!("{}", (*g.borrow().as_ref().unwrap())), format!("{}", (*z.borrow().as_ref().unwrap())), format!("{}", (*r.borrow().as_ref().unwrap())), format!("{}", ({ let __seq_holder = { let __named_array = (*g.borrow().as_ref().unwrap()).0.clone(); __named_array }; let __seq_index = (1) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() })[(0) as usize].clone()), format!("{}", 3usize));
    { let __seq = { let __named_array = (*g.borrow().as_ref().unwrap()).0.clone(); __named_array }; let __outer_idx = (0) as usize; let __idx = (1) as usize; let __rhs = 9; (*__seq.borrow_mut().as_mut().unwrap())[__outer_idx][__idx] = __rhs; };
    let mut h = { let __owned = g.borrow().as_ref().unwrap().__go_value_clone(); Rc::new(RefCell::new(Some(__owned))) };
    { let __seq = { let __named_array = (*h.borrow().as_ref().unwrap()).0.clone(); __named_array }; let __outer_idx = (1) as usize; let __idx = (1) as usize; let __rhs = 7; (*__seq.borrow_mut().as_mut().unwrap())[__outer_idx][__idx] = __rhs; };
    println!("{} {} {} {}", format!("{}", (*g.borrow().as_ref().unwrap())), format!("{}", (*h.borrow().as_ref().unwrap())), format!("{}", (*g.borrow().as_ref().unwrap()) == (*h.borrow().as_ref().unwrap())), format!("{}", (*z.borrow().as_ref().unwrap()) == example_com_deparraylit_dep::r#mod::Grid(Rc::new(RefCell::new(Some([std::array::from_fn::<_, 2, _>(|_| 0), std::array::from_fn::<_, 2, _>(|_| 0)]))))));
    println!("{} {} {} {}", format!("{}", example_com_deparraylit_dep::sum(Rc::new(RefCell::new(Some({ let __arg_holder = r.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() }))))), format!("{}", example_com_deparraylit_dep::sum(Rc::new(RefCell::new(Some(example_com_deparraylit_dep::r#mod::Row(Rc::new(RefCell::new(Some([4i64, 5i64, 6i64]))))))))), format!("{}", (*example_com_deparraylit_dep::identity().borrow().as_ref().unwrap())), format!("{}", { let __recv = example_com_deparraylit_dep::identity(); let __result = (*__recv.borrow().as_ref().unwrap()).trace(); __result }));
    { let __recv = r.clone(); let __recv_ptr: *mut example_com_deparraylit_dep::r#mod::Row = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut example_com_deparraylit_dep::r#mod::Row }; let __result = unsafe { &mut *__recv_ptr }.bump(); __result };
    println!("{}", format!("{}", (*r.borrow().as_ref().unwrap())));
    let mut p = Rc::new(RefCell::new(Some(example_com_deparraylit_dep::r#mod::Path(Rc::new(RefCell::new(Some([example_com_deparraylit_dep::r#mod::Point { x: Rc::new(RefCell::new(Some(1))), y: Rc::new(RefCell::new(Some(2))), ..Default::default() }, example_com_deparraylit_dep::r#mod::Point { x: Rc::new(RefCell::new(Some(3))), y: Rc::new(RefCell::new(Some(4))), ..Default::default() }])))))));
    let mut q = Rc::new(RefCell::new(Some(example_com_deparraylit_dep::r#mod::Path(Rc::new(RefCell::new(Some([example_com_deparraylit_dep::r#mod::Point { x: Rc::new(RefCell::new(Some(5))), y: Rc::new(RefCell::new(Some(6))), ..Default::default() }, Default::default()])))))));
    println!("{} {} {} {}", format!("{}", (*p.borrow().as_ref().unwrap())), format!("{}", (*q.borrow().as_ref().unwrap())), format!("{}", (*{ let __seq_holder = { let __named_array = (*p.borrow().as_ref().unwrap()).0.clone(); __named_array }; let __seq_index = (1) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }.y.borrow().as_ref().unwrap())), format!("{}", (*example_com_deparraylit_dep::show(Rc::new(RefCell::new(Some({ let __arg_holder = q.clone(); let __arg_guard = __arg_holder.borrow(); (*__arg_guard.as_ref().unwrap()).__go_value_clone() })))).borrow().as_ref().unwrap())));
    let mut two = Rc::new(RefCell::new(Some(example_com_deparraylit_dep::r#mod::Pair(Rc::new(RefCell::new(Some([example_com_deparraylit_dep::r#mod::Row(Rc::new(RefCell::new(Some([1i64, 2i64, 3i64])))), example_com_deparraylit_dep::r#mod::Row(Rc::new(RefCell::new(Some([4i64, 5i64, 6i64]))))])))))));
    println!("{} {}", format!("{}", (*two.borrow().as_ref().unwrap())), format!("{}", { let __seq_holder = { let __named_array = { let __seq_holder = { let __named_array = (*two.borrow().as_ref().unwrap()).0.clone(); __named_array }; let __seq_index = (1) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }; __named_array.0.clone() }; let __seq_index = (2) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }));
    let mut ls = Rc::new(RefCell::new(Some(example_com_deparraylit_dep::r#mod::Labels(Rc::new(RefCell::new(Some([example_com_deparraylit_dep::r#mod::Label { s: Rc::new(RefCell::new(Some("a".to_string()))), ..Default::default() }, example_com_deparraylit_dep::r#mod::Label { s: Rc::new(RefCell::new(Some("b".to_string()))), ..Default::default() }])))))));
    println!("{} {}", format!("{}", (*ls.borrow().as_ref().unwrap())), format!("{}", { let __seq_holder = { let __named_array = (*ls.borrow().as_ref().unwrap()).0.clone(); __named_array }; let __seq_index = (0) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }));
    { let __range_holder = { let __named_array = (*g.borrow().as_ref().unwrap()).0.clone(); __named_array }; let __range_guard = __range_holder.borrow(); let __range_values = __range_guard.as_ref().cloned().expect("array value"); std::mem::drop(__range_guard); for (__range_index, row) in __range_values.iter().copied().enumerate() {
        let i = __range_index as i64;
        println!("{} {}", format!("{}", i), format!("{}", format_slice_values(&row)));
    } }
    let mut rows = Rc::new(RefCell::new(Some(vec![example_com_deparraylit_dep::r#mod::Row(Rc::new(RefCell::new(Some([7i64, 8i64, 9i64])))), (*r.borrow().as_ref().unwrap()).__go_value_clone()])));
    let mut m = Rc::new(RefCell::new(Some(BTreeMap::<String, Rc<RefCell<Option<example_com_deparraylit_dep::r#mod::Row>>>>::from([("k".to_string(), Rc::new(RefCell::new(Some(example_com_deparraylit_dep::r#mod::Row(Rc::new(RefCell::new(Some([1i64, 1i64, 1i64]))))))))]))));
    println!("{} {}", format!("{}", format_slice(&rows)), format!("{}", format_map(&m)));
    let mut ptr = Rc::new(RefCell::new(Some(example_com_deparraylit_dep::r#mod::Row(Rc::new(RefCell::new(Some([2i64, 2i64, 2i64])))))));
    { let __recv = ptr.clone(); let __recv_ptr: *mut example_com_deparraylit_dep::r#mod::Row = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut example_com_deparraylit_dep::r#mod::Row }; let __result = unsafe { &mut *__recv_ptr }.bump(); __result };
    println!("{} {}", format!("{}", { let __v = (*ptr.borrow().as_ref().unwrap()).__go_value_clone(); __v }), format!("{}", { let __seq_holder = { let __named_array = (*ptr.borrow().as_ref().unwrap()).0.clone(); __named_array }; let __seq_index = (0) as usize; let __seq_guard = __seq_holder.borrow(); let __seq = __seq_guard.as_ref().unwrap(); __seq[__seq_index].clone() }));
    println!("{} {}", format!("{}", (*origin().borrow().as_ref().unwrap())), format!("{}", (*example_com_deparraylit_dep::identity().borrow().as_ref().unwrap())));
}