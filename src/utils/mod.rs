pub fn type_hint_fn_once_2<A,B,C,F>(f:F)->F
where F:FnOnce(A,B)->C
{
    f
}

#[macro_export]
macro_rules! struct_unit {
    ($name:ident) => {
#[derive(Debug,Default,Clone,Copy)]
pub struct $name;
    };
}

#[macro_export]
macro_rules! derives {
    ($($t:tt)*) => {
        #[derive(Debug,Default,Clone, Copy)]
        $($t)*
    };
}