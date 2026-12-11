#[allow(unused_macros)]
macro_rules! vec {
    () => (GoSlice::new());
    ($__elem:expr; $__n:expr) => (GoSlice::from(std::vec::from_elem($__elem, $__n)));
    ($($__x:expr),+ $(,)?) => (GoSlice::from(<[_]>::into_vec(std::boxed::Box::new([$($__x),+]))));
}
use go2rust_stdlib_stubs::*;
use std::any::Any;
use std::collections::BTreeMap;
use std::error::Error as StdError;
use std::fmt::{Display, Formatter};
use std::sync::{Arc};

fn format_slice<T, C>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[T]> + Clone,
    T: Display,
{
    let __header = slice.lock().unwrap().clone();
    if let Some(ref s) = __header {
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

fn format_slice_wrapped<T, C>(slice: &Arc<GoCell<Option<C>>>) -> String
where
    C: AsRef<[Arc<GoCell<Option<T>>>]>,
    T: Display,
{
    let guard = slice.lock().unwrap();
    if let Some(ref s) = *guard {
        let formatted: Vec<String> = s.as_ref().iter().map(|v| {
            let inner = v.lock().unwrap();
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

fn go_any_try_clone(value: &(dyn Any + Send + Sync)) -> Option<Box<dyn Any + Send + Sync>> {
    if let Some(v) = value.downcast_ref::<i32>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<i64>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<i8>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<i16>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u32>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u64>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u8>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<u16>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<usize>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<isize>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<f64>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<f32>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<&'static str>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<bool>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<char>() { return Some(Box::new(*v) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<String>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    if let Some(v) = value.downcast_ref::<Arc<GoCell<Option<Arc<dyn Fn(Arc<GoCell<Option<Vec<String>>>>, Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>>>>>() { return Some(Box::new(v.clone()) as Box<dyn Any + Send + Sync>); }
    None
}

fn go_any_clone(value: &(dyn Any + Send + Sync)) -> Box<dyn Any + Send + Sync> {
    go_any_try_clone(value).unwrap_or_else(|| panic!("go_any_clone: unsupported dynamic type; add typed lowering instead of cloning Box<dyn Any>"))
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
    go_panic_value_text(__payload)
}

fn go_panic_value_text(__payload: &dyn Any) -> String {
    // A boxed payload holds the Go value itself, so its string is printed
    // as it is.
    if let Some(__text) = __payload.downcast_ref::<String>() {
        return __text.clone();
    }
    if let Some(__text) = __payload.downcast_ref::<&'static str>() {
        return __text.to_string();
    }
    if let Some(__inner) = __payload.downcast_ref::<Box<dyn Any + Send + Sync>>() {
        let __text = go_panic_value_text(&**__inner);
        return __text;
    }
    if let Some(__inner) = __payload.downcast_ref::<Box<dyn Any + Send>>() {
        return go_panic_value_text(&**__inner);
    }
    if let Some(__inner) = __payload.downcast_ref::<Box<dyn Any>>() {
        return go_panic_value_text(&**__inner);
    }
    if let Some(__err) = __payload.downcast_ref::<std::sync::Arc<GoCell<Option<std::sync::Arc<dyn std::error::Error + Send + Sync>>>>>() {
        return __err.lock().unwrap().as_ref().map(|__err| __err.to_string()).unwrap_or_else(|| String::from("nil"));
    }
    macro_rules! go_panic_display_text {
        ($($t:ty),*) => {
            $(if let Some(__value) = __payload.downcast_ref::<$t>() {
                return __value.to_string();
            })*
        };
    }
    go_panic_display_text!(i64, i32, i16, i8, u64, u32, u16, u8, usize, isize, bool, char);
    // Go prints a float in a panic as +1.500000e+000; a float32 is widened
    // to float64 first, as Go's print does.
    let __float = __payload
        .downcast_ref::<f64>()
        .copied()
        .or_else(|| __payload.downcast_ref::<f32>().map(|__value| *__value as f64));
    if let Some(__value) = __float {
        if __value.is_nan() {
            return String::from("NaN");
        }
        if __value.is_infinite() {
            return String::from(if __value > 0.0 { "+Inf" } else { "-Inf" });
        }
        let __text = format!("{:+.6e}", __value);
        if let Some((__mantissa, __exponent)) = __text.split_once('e') {
            let __exponent: i32 = __exponent.parse().unwrap_or(0);
            return format!("{}e{}{:03}", __mantissa, if __exponent < 0 { '-' } else { '+' }, __exponent.abs());
        }
        return __text;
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

pub(crate) const PAGE: &'static str = concat!(
    "{{define \"tag\"}}<{{.}}>{{end -}}",
    "\n{{.Name}} is {{.Age}}; {{.Greet",
    "ing \"Hi\"}}; {{upper .Name}}; {{.",
    "Initial}}\n{{range $i, $t := .Tag",
    "s}}{{if $i}}, {{end}}{{template ",
    "\"tag\" $t}}{{else}}no tags{{end}}",
    "\n{{with .Boss}}boss {{.Name}}{{e",
    "lse}}no boss{{end}}\n{{if and (gt",
    " .Age 30) (lt .Age 40)}}thirties",
    "{{else if ge .Age 40}}older{{els",
    "e}}younger{{end}}\n{{len .Tags}} ",
    "{{index .Tags 0}} {{printf \"%05.",
    "1f|%q\" 3.14159 .Name}} {{.Name |",
    " printf \"%s!\" | upper}}\n{{.Check",
    "}} {{join .Tags \"+\"}} {{html \"<b",
    ">\"}} {{js \"it's\"}} {{urlquery \"a",
    " b\"}}\n",
);


#[derive(Debug, Clone)]
pub struct Person {
    pub name: Arc<GoCell<Option<String>>>,
    pub age: Arc<GoCell<Option<i64>>>,
    pub tags: Arc<GoCell<Option<Vec<String>>>>,
    pub boss: Arc<GoCell<Option<Person>>>,
    pub extra: Arc<GoCell<Option<String>>>,
}

impl Person {
    pub fn __go_value_clone(&self) -> Self {
        let __go_clone_0_0 = { let __guard = self.name.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_1_0 = { let __guard = self.age.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_2_0 = { let __guard = self.tags.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        let __go_clone_3_0 = self.boss.clone();
        let __go_clone_4_0 = { let __guard = self.extra.lock().unwrap(); Arc::new(GoCell::new((*__guard).clone())) };
        Self {
            name: __go_clone_0_0,
            age: __go_clone_1_0,
            tags: __go_clone_2_0,
            boss: __go_clone_3_0,
            extra: __go_clone_4_0,
        }
    }
}


impl Default for Person {
    fn default() -> Self {
        let __go_default_0_0 = Arc::new(GoCell::new(Some(String::new())));
        let __go_default_1_0 = Arc::new(GoCell::new(Some(0)));
        let __go_default_2_0 = Arc::new(GoCell::new(None));
        let __go_default_3_0 = Arc::new(GoCell::new(None));
        let __go_default_4_0 = Arc::new(GoCell::new(Some(String::new())));
        Self {
            name: __go_default_0_0,
            age: __go_default_1_0,
            tags: __go_default_2_0,
            boss: __go_default_3_0,
            extra: __go_default_4_0,
        }
    }
}

impl std::fmt::Display for Person {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let __go_fmt_0 = format!("{}", (*self.name.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_1 = format!("{}", (*self.age.lock().unwrap().as_ref().unwrap()));
        let __go_fmt_2 = format!("{}", format_slice(&self.tags));
        let __go_fmt_3 = format!("{}", { let __guard = self.boss.lock().unwrap(); match __guard.as_ref() { Some(__v) => format!("{:p}", __v as *const _), None => "<nil>".to_string() } });
        let __go_fmt_4 = format!("{}", (*self.extra.lock().unwrap().as_ref().unwrap()));
        write!(f, "{{{} {} {} {} {}}}", __go_fmt_0, __go_fmt_1, __go_fmt_2, __go_fmt_3, __go_fmt_4)
    }
}


impl Person {
    pub fn greeting(&self, prefix: Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> {
        return Arc::new(GoCell::new(Some({
            let mut __s = String::new();
            __s.push_str(&format!("{}", { let __v = (*prefix.lock().unwrap().as_ref().unwrap()).clone(); __v }));
            __s.push_str(&format!("{}", ", ".to_string()));
            __s.push_str(&format!("{}", (*self.name.clone().lock().unwrap().as_ref().unwrap())));
            __s
        })));
    }

    pub fn initial(&self) -> Arc<GoCell<Option<String>>> {
        Arc::new(GoCell::new(Some({ let __s = &((*self.name.lock().unwrap().as_ref().unwrap()).clone()); let __high = (1) as usize; __s[..__high].to_string() })))
    }

    pub fn check(&self) -> (Arc<GoCell<Option<String>>>, Arc<GoCell<Option<Arc<dyn StdError + Send + Sync>>>>) {
        if { let __tmp_x = (*self.age.lock().unwrap().as_ref().unwrap()); let __tmp_y = 0; __tmp_x < __tmp_y } {
        return (
            Arc::new(GoCell::new(Some("".to_string()))),
            Arc::new(GoCell::new(Some(Arc::<dyn StdError + Send + Sync>::from(Box::<dyn StdError + Send + Sync>::from("negative age".to_string())))))
        );
    }
        (Arc::new(GoCell::new(Some("fine".to_string()))), Arc::new(GoCell::new(None)))
    }
}

fn main() {
    go_install_panic_exit();
    ::internal_bytealg::__go_init_all();
    ::internal_stringslite::__go_init_all();
    ::io::__go_init_all();
    ::math_bits::__go_init_all();
    ::strings::__go_init_all();
    ::unicode::__go_init_all();
    ::unicode_utf8::__go_init_all();

    let mut funcs = Arc::new(GoCell::new(Some(template_FuncMap(Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<Box<dyn Any + Send + Sync>>>>>::from([("upper".to_string(), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<String>>>| -> Arc<GoCell<Option<String>>> { strings::to_upper(__arg0) }) as Arc<dyn Fn(Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>)))) as Box<dyn Any + Send + Sync>)))), ("join".to_string(), Arc::new(GoCell::new(Some(Box::new(Arc::new(GoCell::new(Some(Arc::new(move |__arg0: Arc<GoCell<Option<Vec<String>>>>, __arg1: Arc<GoCell<Option<String>>>| -> Arc<GoCell<Option<String>>> { strings::join(__arg0, __arg1) }) as Arc<dyn Fn(Arc<GoCell<Option<Vec<String>>>>, Arc<GoCell<Option<String>>>) -> Arc<GoCell<Option<String>>> + Send + Sync>)))) as Box<dyn Any + Send + Sync>))))]))))))));
    let (mut __go_mv_1_0, mut __go_mv_1_1) = {
        let __recv = {
            let __recv = template::new("page".to_string());
            let __result = (*__recv.lock().unwrap().as_mut().unwrap()).funcs(
                funcs.clone(),
            );
            __result
        };
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).parse(
            concat!(
                "{{define \"tag\"}}<{{.}}>{{end -}}",
                "\n{{.Name}} is {{.Age}}; {{.Greet",
                "ing \"Hi\"}}; {{upper .Name}}; {{.",
                "Initial}}\n{{range $i, $t := .Tag",
                "s}}{{if $i}}, {{end}}{{template ",
                "\"tag\" $t}}{{else}}no tags{{end}}",
                "\n{{with .Boss}}boss {{.Name}}{{e",
                "lse}}no boss{{end}}\n{{if and (gt",
                " .Age 30) (lt .Age 40)}}thirties",
                "{{else if ge .Age 40}}older{{els",
                "e}}younger{{end}}\n{{len .Tags}} ",
                "{{index .Tags 0}} {{printf \"%05.",
                "1f|%q\" 3.14159 .Name}} {{.Name |",
                " printf \"%s!\" | upper}}\n{{.Check",
                "}} {{join .Tags \"+\"}} {{html \"<b",
                ">\"}} {{js \"it's\"}} {{urlquery \"a",
                " b\"}}\n",
            ).to_string(),
        );
        __result
    };
    let mut t = template::must(__go_mv_1_0.clone(), { let __err_source = __go_mv_1_1.clone(); let __err_copy = (*__err_source.lock().unwrap()).clone(); Arc::new(GoCell::new(__err_copy)) });
    let mut ada = Arc::new(GoCell::new(Some(Person {
        name: Arc::new(GoCell::new(Some("Ada".to_string()))),
        age: Arc::new(GoCell::new(Some(36))),
        tags: Arc::new(GoCell::new(Some(vec!["math".to_string(), "engines".to_string()]))),
        boss: Arc::new(GoCell::new(Some(Person { name: Arc::new(GoCell::new(Some("Charles".to_string()))), ..Default::default() }))).clone(),
        ..Default::default()
    })));
    {
        let mut err = { let __recv = t.clone(); let __recv_ptr: *mut template_Template = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut template_Template }; let __result = unsafe { &mut *__recv_ptr }.execute({ let __go_arg = os::Stdout().clone(); __go_arg }, ada.clone()); __result };;
        if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
            println!("{} {}", format!("{}", "error:".to_string()), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));;
        }
    }
    let mut bob = Arc::new(GoCell::new(Some(Person { name: Arc::new(GoCell::new(Some("Bob".to_string()))), age: Arc::new(GoCell::new(Some(-1))), ..Default::default() })));
    {
        let mut err = { let __recv = t.clone(); let __recv_ptr: *mut template_Template = { let mut __recv_guard = __recv.lock().unwrap(); __recv_guard.as_mut().unwrap() as *mut template_Template }; let __result = unsafe { &mut *__recv_ptr }.execute({ let __go_arg = os::Stdout().clone(); __go_arg }, bob.clone()); __result };;
        if { let __nil_result = (*err.lock().unwrap()).is_some(); __nil_result } {
            println!("{} {}", format!("{}", "\nerror:".to_string()), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));;
        }
    }
    let (_, mut err) = {
        let __recv = template::new("bad".to_string());
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).parse(
            "{{.Name".to_string(),
        );
        __result
    };
    println!("{} {}", format!("{}", "parse error:".to_string()), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    { let __rhs_holder = {
        let __recv = template::must({
            let __recv = template::new("m".to_string());
            let __result = (*__recv.lock().unwrap().as_mut().unwrap()).parse(
                "{{.Missing}}".to_string(),
            );
            __result
        });
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).execute(
            { let __go_arg = os::Stdout().clone(); __go_arg },
            ada.clone(),
        );
        __result
    }.clone(); let new_val = (*__rhs_holder.lock().unwrap()).clone(); *err.lock().unwrap() = new_val; };
    println!("{} {}", format!("{}", "\nexec error:".to_string()), format!("{}", { let __text = match err.lock().unwrap().as_ref() { Some(__value) => format!("{}", __value), None => "<nil>".to_string() }; __text }));
    let mut m = Arc::new(GoCell::new(Some(BTreeMap::<String, Arc<GoCell<Option<i64>>>>::from([("b".to_string(), Arc::new(GoCell::new(Some(2i64)))), ("a".to_string(), Arc::new(GoCell::new(Some(1i64))))]))));
    {
        let __recv = template::must({
            let __recv = template::new("map".to_string());
            let __result = (*__recv.lock().unwrap().as_mut().unwrap()).parse(
                "{{range $k, $v := .}}{{$k}}={{$v}} {{end}}\n".to_string(),
            );
            __result
        });
        let __result = (*__recv.lock().unwrap().as_mut().unwrap()).execute(
            { let __go_arg = os::Stdout().clone(); __go_arg },
            m.clone(),
        );
        __result
    };
}

impl GoValueClone for Person {
    fn go_value_clone(&self) -> Self {
        self.__go_value_clone()
    }
}
