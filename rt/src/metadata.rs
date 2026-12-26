#[macro_export]
macro_rules! go_metadata {
    (@type [] $create:expr) => {{
        static TYPE_: std::sync::OnceLock<&'static $crate::Type> = std::sync::OnceLock::new();
        let describe_: fn() -> &'static $crate::Type = || $create;
        *TYPE_.get_or_init(describe_)
    }};
    (@type [$($tp:ident),+] $create:expr) => { $create };
    (struct $name:ident $(<$($tp:ident: [$($bound:tt)+]),+>)? ($go:expr, $pkg:literal, $size:expr, $cmp:ident $(as $original_type:literal)?) $([marker $marker:ident : $mt:ty])? {
        $(
            $($vis:ident $(($home:literal))? $([$embed:ident])? $f:ident : $ft:ty $(as $original:literal)? $(=> $tag:literal)?)?
            $([blank $(($blank_home:literal))? $blank:ident : $bt:ty $(=> $btag:literal)?])?,
        )*
    } $($methods:tt)*) => {
        $crate::go_metadata!(@zero $name [$($($tp),+)?] {
            $($($f,)? $($blank,)?)*
            $($marker,)?
        });
        $crate::go_metadata!(@compare $cmp $name [$($($tp),+)?] { $($($f: $ft,)?)* });
        $crate::go_metadata!(@impl $name [$($($tp: [$($bound)+]),+)?] ($go, $pkg, $size, $cmp, Struct) [$name $($original_type)?] {
            let _: fn(&Self) = |s_| {
                let Self { $($($f: _,)? $($blank: _,)?)* $($marker: _,)? } = s_;
                $(
                    $($crate::go_metadata!(@check s_.$f: $ft);)?
                    $($crate::go_metadata!(@check s_.$blank: $bt);)?
                )*
                $($crate::go_metadata!(@check s_.$marker: $mt);)?
            };
            $crate::Parts::Struct(|| vec![
                $(
                    $($crate::Field::new::<$ft>(
                        $crate::go_metadata!(@name $f $($original)?),
                        std::mem::offset_of!(Self, $f),
                        $crate::go_metadata!(@package $vis $pkg $($home)?),
                        $crate::go_metadata!(@embedded $($embed)?),
                        $crate::go_metadata!(@tag $($tag)?),
                    ),)?
                    $($crate::Field::new::<$bt>(
                        "_", std::mem::offset_of!(Self, $blank), $crate::go_metadata!(@package private $pkg $($blank_home)?), false,
                        $crate::go_metadata!(@tag $($btag)?),
                    ),)?
                )*
            ])
        } $($methods)*);
    };
    (newtype $name:ident $(<$($tp:ident: [$($bound:tt)+]),+>)? $($marked:ident)?
        ($go:expr, $pkg:literal, $size:expr, $cmp:ident $(as $original:literal)?, $kind:ident)
        $inner:ty $(, $flag:ident)* => $parts:expr; $($methods:tt)*) => {
        $crate::go_newtype!($name $(<$($tp),+>)? $($marked)?, $inner $(, $flag)*);
        $crate::go_metadata!(@impl $name [$($($tp: [$($bound)+]),+)?] ($go, $pkg, $size, $cmp, $kind) [$name $($original)?] {
            let _: fn(&Self) = |s_| {
                $crate::go_metadata!(@tuple s_ [$($($tp),+)?] $($marked)?);
                $crate::go_metadata!(@check s_.0: $inner);
            };
            $parts
        } $($methods)*);
    };
    (methods $name:ident $(<$($tp:ident: [$($bound:tt)+]),+>)? ($pkg:literal) $($methods:tt)*) => {
        impl$(<$($tp: $($bound)+),+>)? $crate::native::RuntimeMethods for $name$(<$($tp),+>)? {
            fn value_methods() -> std::vec::Vec<$crate::Method> {
                $crate::go_metadata!(@methods value [$name] $pkg $($methods)*)
            }
            fn pointer_methods() -> std::vec::Vec<$crate::Method> {
                $crate::go_metadata!(@methods pointer [$name] $pkg $($methods)*)
            }
        }
    };
    (@tuple $s:ident $args:tt) => {
        let Self(_) = $s;
    };
    (@tuple $s:ident [$($tp:ident),+] marked) => {
        let Self(_, _) = $s;
        $crate::go_metadata!(@check $s.1: std::marker::PhantomData<fn() -> ($($tp,)+)>);
    };
    (interface $name:ident $(<$($tp:ident: [$($bound:tt)+]),+>)?
        ($go:expr, $pkg:literal, $inner:ident) { $($key:literal => $ft:ty,)* }) => {
        $crate::go_metadata!(@interface [$name $(<$($tp),+>)?] $inner);
        impl$(<$($tp: $($bound)+),+>)? $crate::go::GoType for $name$(<$($tp),+>)? {
            fn go_type() -> &'static $crate::Type {
                $crate::go_metadata!(@type [$($($tp),+)?] $crate::describe_interface::<Self>($go, $pkg, &[$($key),*],
                    || vec![$(<$ft as $crate::go::GoType>::go_type),*]))
            }
        }
    };
    (@interface [$($name:tt)+] Iface) => { $crate::go_interface!($($name)+); };
    (@interface [$($name:tt)+] NonEmpty) => { $crate::go_interface!($($name)+: NonEmpty); };
    (@zero $name:ident $args:tt { $($f:ident,)* }) => {
        $crate::go_struct!(@zero ($crate::go::GoValue) $name $args { $($f),* });
    };
    (@check $s:ident.$f:tt: $t:ty) => {
        let actual_ = [&$s.$f];
        let _: [&$t; 1] = actual_;
    };
    (@name $rust:ident) => { stringify!($rust) };
    (@name $rust:ident $go:literal) => { $go };
    (@package exported $pkg:literal) => { "" };
    (@package private $pkg:literal) => { $pkg };
    (@package private $pkg:literal $home:literal) => { $home };
    (@embedded embedded) => { true };
    (@embedded) => { false };
    (@tag $tag:literal) => { $tag };
    (@tag) => { "" };
    (@compare plain $name:ident $args:tt $fields:tt) => {};
    (@compare $cmp:ident $name:ident $args:tt { $($f:ident: $ft:ty,)* }) => {
        $crate::go_struct!(@compare $name $args { $($f: $ft),* });
    };
    (@describe plain) => { $crate::describe::<Self> };
    (@describe instance) => { $crate::describe_instance::<Self> };
    (@describe comparable) => { $crate::describe_comparable::<Self> };
    (@impl $name:ident [$($tp:ident: [$($bound:tt)+]),*] ($go:expr, $pkg:literal, $size:expr, $cmp:ident, $kind:ident)
        $owner:tt $parts:block $($methods:tt)*) => {
        impl<$($tp: $($bound)+),*> $crate::go::GoType for $name<$($tp),*> {
            fn go_type() -> &'static $crate::Type {
                $crate::go_metadata!(@type [$($tp),*] $crate::go_metadata!(@describe $cmp)($go, $pkg, $crate::Kind::$kind, $size,
                    || $crate::go_metadata!(@methods value $owner $pkg $($methods)*), $parts))
            }
            fn ptr_methods() -> std::vec::Vec<$crate::Method> {
                $crate::go_metadata!(@methods pointer $owner $pkg $($methods)*)
            }
        }
    };
    (@methods $table:ident $owner:tt $pkg:literal) => { std::vec::Vec::new() };
    (@methods value $owner:tt $pkg:literal runtime) => { <Self as $crate::native::RuntimeMethods>::value_methods() };
    (@methods pointer $owner:tt $pkg:literal runtime) => { <Self as $crate::native::RuntimeMethods>::pointer_methods() };
    (@methods $table:ident $owner:tt $pkg:literal
        $($how:ident $([$opaque:ident])? $m:ident $(as $go:literal)? ($($a:ident: $at:ty),*) -> $ret:ty = $key:literal $(=> $path:tt)?;)+) => {{
        #[allow(unused_mut)]
        let mut methods_ = std::vec::Vec::with_capacity(0 $(+ $crate::go_metadata!(@count $table $how))+);
        $(
            $crate::go_metadata!(@entry methods_ $table $how [$($opaque)?] $owner $pkg $m $($go)?
                ($($a: $at),*) -> $ret = $key $($path)?);
        )+
        methods_
    }};
    (@entry $out:ident value pointer $($rest:tt)*) => {};
    (@entry $out:ident $table:ident $how:ident $opaque:tt $owner:tt $pkg:literal $m:ident $($go:literal)?
        ($($a:ident: $at:ty),*) -> $ret:ty = $key:literal $($path:tt)?) => {{
        let f_: fn($crate::Receiver, $($at),*) -> $ret = |r_, $($a),*| {
            let receiver_ = *r_.get::<$crate::go_metadata!(@receiver $table)>();
            $crate::go_metadata!(@call $table $how receiver_ $owner $pkg $m $($go)? ($($a),*) $($path)?)
        };
        $out.push($crate::go_metadata!(@method $opaque $table $key f_));
    }};
    (@owner [$name:ident $($go:literal)?]) => { $crate::go_metadata!(@name $name $($go)?) };
    (@count value pointer) => { 0 };
    (@count $table:ident $how:ident) => { 1 };
    (@method [] $table:ident $key:literal $f:ident) => {
        $crate::Method::new($key, $f)
    };
    (@method [opaque] $table:ident $key:literal $f:ident) => { $crate::Method::opaque($key, $f) };
    (@receiver value) => { Self };
    (@receiver pointer) => { $crate::Ptr<Self> };
    (@call value value $r:ident $owner:tt $pkg:literal $m:ident $($go:literal)? ($($a:ident),*)) => {
        Self::$m($r, $($a),*)
    };
    (@call pointer pointer $r:ident $owner:tt $pkg:literal $m:ident $($go:literal)? ($($a:ident),*)) => {
        Self::$m($r, $($a),*)
    };
    (@call pointer value $r:ident $owner:tt $pkg:literal $m:ident $($go:literal)? ($($a:ident),*)) => {
        Self::$m($r.load_receiver(concat!($pkg, ".", $crate::go_metadata!(@owner $owner), ".", $crate::go_metadata!(@name $m $($go)?)), $crate::go_metadata!(@owner $owner)), $($a),*)
    };
    (@call value promoted $r:ident $owner:tt $pkg:literal $m:ident $($go:literal)? ($($a:ident),*) { |$v:ident| $val:expr, |$p:ident| $ptr:expr }) => {{
        let $v = $r;
        $val
    }};
    (@call pointer promoted $r:ident $owner:tt $pkg:literal $m:ident $($go:literal)? ($($a:ident),*) { |$v:ident| $val:expr, |$p:ident| $ptr:expr }) => {{
        let $p = $r;
        $ptr
    }};
    (@call pointer pointer $r:ident $owner:tt $pkg:literal $m:ident $($go:literal)? ($($a:ident),*) { |$p:ident| $ptr:expr }) => {{
        let $p = $r;
        $ptr
    }};
}
