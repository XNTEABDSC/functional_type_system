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


/*
#[derive(Debug,Default,Clone, Copy,PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
*/
#[macro_export]
macro_rules! new_type {
    ($(#[$meta:meta])* $vis:vis $fname:ident) => {
$(#[$meta])*
#[derive(Debug,Default,Clone, Copy,PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
$vis struct $fname;
    };
    ($(#[$meta:meta])* $vis:vis $fname:ident < $($tp:ident),* >) => {
$(#[$meta])*
#[derive(Debug,Default,Clone, Copy,PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
$vis struct $fname<$($tp),*>( $(pub $tp ),* );
    };
}


#[macro_export]
macro_rules! new_type_func {
    ($(#[$meta:meta])* $vis:vis $fname:ident -> $tname:ident) => {

// $(#[$meta])*
// #[doc = concat!( "to [`",stringify!($tname),"`]" )]
// #[derive(Debug,Default,Clone, Copy)]
// #[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
// $vis struct $fname;

$crate::new_type!{
    $(#[$meta])*
    #[doc = concat!( "to [`",stringify!($tname),"`]" )]
    $vis $fname
}

impl<T> $crate::func::TFunc<T> for $fname{
    type Output=$tname<T>;
}
impl<T> $crate::func::Func<T> for $fname{
    fn call(self,i:T)->Self::Output{
        $tname(i)
    }
}
    };
}

#[macro_export]
macro_rules! new_type_func_2 {
    ($(#[$meta:meta])* $vis:vis $fname:ident -> $tname:ident) => {
$crate::new_type!{
    $(#[$meta])*
    #[doc = concat!( "to [`",stringify!($tname),"`]" )]
    $vis $fname
}
impl<A,B> $crate::func::TFunc<(A,B)> for $fname{
    type Output=$tname<A,B>;
}
impl<A,B> $crate::func::Func<(A,B)> for $fname{
    fn call(self,(a,b):(A,B))->Self::Output{
        $tname(a,b)
    }
}
    };
}