
pub trait TFunc<I> {
    type Output;
}

pub trait Func<I>:TFunc<I>{
    fn call(self,i:I)->Self::Output;
}

pub trait BiTFunc<O>:TFunc<Self::Input,Output = O>
{
    type Input;
}

pub trait BiFunc<O>:BiTFunc<O> + Func<Self::Input,Output = O> {
    fn inv_call(self,o:Self::Output)->Self::Input;
}

#[macro_export]
macro_rules! new_type_func {
    ($(#[$meta:meta])* $vis:vis $fname:ident -> $tname:ident) => {
$(#[$meta])*
#[doc = concat!( "to [`",stringify!($tname),"`]" )]
#[derive(Debug,Default,Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
$vis struct $fname;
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
$(#[$meta])*
#[doc = concat!( "to [`",stringify!($tname),"`]" )]
#[derive(Debug,Default,Clone, Copy)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
$vis struct $fname;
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

/**
impl [`TFunc`] [`Func`] [`BiTFunc`] [`BiFunc`] by a easy way.

# Example

```
pub struct TupSwap;
# functional_type_system::
impl_func!(
<A,B> for
TupSwap : (A,B) >< (B,A),
|_,(a,b)|(b,a),
|_,(b,a)|(a,b)
);
# use functional_type_system::func::*;
let a=(1,2);
let b=TupSwap.call(a);
assert_eq!(b,(2,1));
let a2=TupSwap.inv_call(b);
assert_eq!(a2,a);
```

another

```
pub struct FAdd;
# use std::ops::Add;
# functional_type_system::
impl_func!(
<A,B,C> where {A:Add<B,Output = C>}
for FAdd :
(A,B) > C,
|_,(a,b)|a.add(b)
);
# use functional_type_system::func::*;
assert_eq!( FAdd.call((1,2)), 3 );
```
*/
#[macro_export]
macro_rules! impl_func {
{ $(< $($g:tt),+ >)? $(where { $($where:tt)+ })? for $name:ty : $a:ty >< $b:ty,$a2b:expr$(,)?} => {
	$crate::impl_func!{$(< $($g),+ >)? $(where {$($where)+})? for $name : $a >< $b}
	impl $(< $($g),+ >)? $crate::func::Func<$a> for $name
	$(where $($where)+)?
	{
		fn call(self,i:$a)->Self::Output{
			let f=$crate::utils::type_hint_fn_once_2::<Self,$a,$b,_>($a2b);
			f(self,i)
		}
	}
};
{$(< $($g:tt),+ >)? $(where { $($where:tt)+ })? for $name:ty : $a:ty >< $b:ty } => {
	$crate::impl_func!{$(< $($g),+ >)? $(where {$($where)+})? for $name : $a > $b}
	impl$(< $($g),+ >)? $crate::func::BiTFunc<$b> for $name
	$(where $($where)+)?
	{
		type Input=$a;
	}
};
{$(< $($g:tt),+ >)? $(where { $($where:tt)+ })? for $name:ty : $a:ty >< $b:ty,$a2b:expr,$b2a:expr$(,)?} => {
	$crate::impl_func!{$(< $($g),+ >)? $(where {$($where)+})? for $name : $a >< $b,$a2b}
	impl$(< $($g),+ >)? $crate::func::BiFunc<$b> for $name
	$(where $($where)+)?
	{
		fn inv_call(self,o:$b)->Self::Input{
			let f=$crate::utils::type_hint_fn_once_2::<Self,$b,$a,_>($b2a);
			f(self,o)
		}
	}
};
{$(< $($g:tt),+ >)? $(where { $($where:tt)+ })? for $name:ty : $a:ty > $b:ty,$a2b:expr$(,)?} => {
	$crate::impl_func!{$(< $($g),+ >)? $(where {$($where)+})? for $name : $a > $b}
	impl$(< $($g),+ >)? $crate::func::Func<$a> for $name
	$(where $($where)+)?
	{
		fn call(self,i:$a)->Self::Output{
			let f=$crate::utils::type_hint_fn_once_2::<Self,$a,$b,_>($a2b);
			f(self,i)
		}
	}
};
// ($(< $($g:tt),+ >)? for $name:ty $({ where $($where:tt)+ })? : ($a:ty) $a2b:expr) => {
// 	$crate::impl_func!{$(< $($g),+ >)? for $name $({where $($where)+})? : ($a) -> (()) $a2b}
// };
($(< $($g:tt),+ >)? $(where { $($where:tt)+ })? for $name:ty : $a:ty > $b:ty ) => {
	impl$(< $($g),+ >)? $crate::func::TFunc<$a> for $name
	$(where $($where)+)?
	{
		type Output=$b;
	}
};
}

pub fn call<F,I,O>(i:I,f:F)->O
where F:Func<I,Output = O>
{
	f.call(i)
}

#[cfg(test)]
mod test{
pub struct TupleSwap;

impl_func!(
<A,B> for
TupleSwap : (A,B) >< (B,A),
|_,(a,b)|(b,a),
|_,(b,a)|(a,b)
);


}