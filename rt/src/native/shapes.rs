#![allow(nonstandard_style, unused_variables)]
use crate as gort;
use crate::prelude::*;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Struct_Size_Mallocs_Frees_5c56fa_<T0_, T1_, T2_> {
    pub Size: T0_,
    pub Mallocs: T1_,
    pub Frees: T2_,
}
go_struct!(Struct_Size_Mallocs_Frees_5c56fa_<T0_, T1_, T2_> parts { Size: T0_, Mallocs: T1_, Frees: T2_ } compare { Size: T0_, Mallocs: T1_, Frees: T2_ });
impl<T0_: GoValue, T1_: GoValue, T2_: GoValue> GoType for Struct_Size_Mallocs_Frees_5c56fa_<T0_, T1_, T2_> {
    fn go_type() -> &'static gort::Type {
        gort::describe_struct::<Self>(|| format!("struct {{ Size {}; Mallocs {}; Frees {} }}", <T0_ as GoType>::go_type().name, <T1_ as GoType>::go_type().name, <T2_ as GoType>::go_type().name), || vec![], || vec![gort::Field::new::<T0_>("Size", std::mem::offset_of!(Self, Size), "", false, ""), gort::Field::new::<T1_>("Mallocs", std::mem::offset_of!(Self, Mallocs), "", false, ""), gort::Field::new::<T2_>("Frees", std::mem::offset_of!(Self, Frees), "", false, "")])
    }
    fn ptr_methods() -> std::vec::Vec<gort::Method> {
        vec![]
    }
}
