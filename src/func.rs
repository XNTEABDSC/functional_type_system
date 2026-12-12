
pub trait TFunc<I> {
    type Output;
}

pub trait Func<I>:TFunc<I>{
    fn call(self,i:I)->Self::Output;
}

/**
a single [`Func`] or [`TFunc`] impl block
*/
#[macro_export]
macro_rules! impl_func_block {
{$(<$($g:tt),+>)? $(where { $($where:tt)+ })? : $f:ty , $i:ty > $o:ty as $i2o:expr$(,)?} => {
	impl $(<$($g),+>)? $crate::func::Func<$i> for $f
	$(where $($where)+)?
	{
		fn call(self,i:$i)->Self::Output{
			let f=$crate::utils::type_hint_fn_once_2::<Self,$i,$o,_>($i2o);
			f(self,i)
		}
	}
};
($(<$($g:tt),+>)? $(where { $($where:tt)+ })? : $f:ty , $i:ty > $o:ty ) => {
	impl $(<$($g),+>)? $crate::func::TFunc<$i> for $f
	$(where $($where)+)?
	{
		type Output=$o;
	}
};

}


/**
impl [`TFunc`] [`Func`] by a easy way.

# Example

```
pub struct TupSwap;
# functional_type_system::
impl_func!(
<A,B>:
TupSwap , (A,B) > (B,A) as 
|_,(a,b)|(b,a)
);

# use functional_type_system::func::*;
let a=(1,2);
let b=TupSwap.call(a);
assert_eq!(b,(2,1));
```

another

```
pub struct FAdd;
# use std::ops::Add;
# functional_type_system::
impl_func!(
<A,B,C> where {A:Add<B,Output = C>}:
FAdd , (A,B) > C as 
|_,(a,b)|a.add(b)
);
# use functional_type_system::func::*;
assert_eq!( FAdd.call((1,2)), 3 );
```
*/

#[macro_export]
macro_rules! impl_func {

($(<$($g:tt),+>)? $(where { $($where:tt)+ })? : $fa:ty , $i:ty > $o:ty ) => {
	$crate::impl_func_block!{ $(<$($g),+>)? $(where {$($where)+})? : $fa , $i > $o}
};

{$(<$($g:tt),+>)? $(where { $($where:tt)+ })? : $fa:ty , $i:ty > $o:ty as $i2o:expr$(,)?} => {
	// $crate::impl_func!{$(< $($g),+ >)? $(where {$($where)+})? $fa : $i > $o}
	$crate::impl_func_block!{ $(<$($g),+>)? $(where {$($where)+})? : $fa , $i > $o}
	$crate::impl_func_block!{ $(<$($g),+>)? $(where {$($where)+})? : $fa , $i > $o as  $i2o}
};

{$(<$($g:tt),+>)? $(where { $($where:tt)+ })? : $fa:ty >< $fb:ty , $i:ty >< $o:ty } => {
	// $crate::impl_func!{$(< $($g),+ >)? $(where {$($where)+})? $fa : $i > $o}
	// $crate::impl_func!{$(< $($g),+ >)? $(where {$($where)+})? $fb : $o > $i}
	$crate::impl_func_block!{ $(<$($g),+>)? $(where {$($where)+})? : $fa , $i > $o}
	$crate::impl_func_block!{ $(<$($g),+>)? $(where {$($where)+})? : $fb , $o > $i}

};

{$(<$($g:tt),+>)? $(where { $($where:tt)+ })? : $fa:ty >< $fb:ty , $i:ty >< $o:ty as $i2o:expr$(,)?} => {
	
	// $crate::impl_func!{$(< $($g),+ >)? $(where {$($where)+})? $fa : $i > $o , $i2o}
	// $crate::impl_func!{$(< $($g),+ >)? $(where {$($where)+})? $fb : $o > $i}

	$crate::impl_func_block!{ $(<$($g),+>)? $(where {$($where)+})? : $fa , $i > $o as  $i2o}
	$crate::impl_func_block!{ $(<$($g),+>)? $(where {$($where)+})? : $fa , $i > $o}
	$crate::impl_func_block!{ $(<$($g),+>)? $(where {$($where)+})? : $fb , $o > $i}
};

{$(<$($g:tt),+>)? $(where { $($where:tt)+ })? : $fa:ty >< $fb:ty , $i:ty >< $o:ty as $i2o:expr, $o2i:expr$(,)?} => {
	// $crate::impl_func!{$(< $($g),+ >)? $(where {$($where)+})? $fa : $i > $o , $i2o}
	// $crate::impl_func!{$(< $($g),+ >)? $(where {$($where)+})? $fb : $o > $i , $o2i}
	$crate::impl_func_block!{ $(<$($g),+>)? $(where {$($where)+})? : $fa , $i > $o as  $i2o}
	$crate::impl_func_block!{ $(<$($g),+>)? $(where {$($where)+})? : $fa , $i > $o}
	$crate::impl_func_block!{ $(<$($g),+>)? $(where {$($where)+})? : $fb , $o > $i as  $o2i}
	$crate::impl_func_block!{ $(<$($g),+>)? $(where {$($where)+})? : $fb , $o > $i}
};

}

// impl_func!(
// 	:(),()>()
// );

pub fn call<F,I,O>(i:I,f:F)->O
where F:Func<I,Output = O>
{
	f.call(i)
}
