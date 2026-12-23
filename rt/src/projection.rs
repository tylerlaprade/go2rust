#[macro_export]
macro_rules! addr {
    ($root:tt $([$head:expr])* $(.$field:tt $([$index:expr])*)*) => {
        ($root).field(|p| unsafe {
            std::ptr::addr_of_mut!((*p)$([$head])* $(.$field $([$index])*)*)
        })
    };
}

#[macro_export]
macro_rules! get {
    ($root:tt $([$head:expr])* $(.$field:tt $([$index:expr])*)*) => {
        ($root).field(|p| unsafe {
            std::ptr::addr_of!((*p)$([$head])* $(.$field $([$index])*)*).cast_mut()
        }).load()
    };
}

#[macro_export]
macro_rules! set {
    ($root:tt $([$head:expr])* $(.$field:tt $([$index:expr])*)* = $value:expr) => {{
        let (base, next) = ($root, $value);
        $crate::addr!(base $([$head])* $(.$field $([$index])*)*).store(next)
    }};
}
