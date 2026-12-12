//! I recommend using tuple param instead of currying 
//! 
//! because name is required for each partial func
//! 
//! while partial function by Chain(FTuple2C0(...),F) is possible
//! 
//! unless you found that partial func is useful e.g. [`HMapF`][crate::hlist::HMapF] implements [`BiFunc`][crate::func::BiFunc]

use crate::{bijective::Inverse, impl_bijective, impl_func, new_type_func};

/// `(a,b)` <-> `(b,a)`
#[derive(Debug,Default,Clone, Copy)]
pub struct Tup2Swap;

impl_func!(
    <A,B> :
    Tup2Swap , (A,B) > (B,A) as 
    |_,(a,b)|(b,a)
);
// impl_bijective!(<> : Tup2Swap><);

new_type_func!(pub FTup2 -> FTup2C0);

/// `FTup2C0(a).call(b)` -> `(a,b)`
#[derive(Debug,Default,Clone, Copy)]
pub struct FTup2C0<A>(pub A);

impl_func!(
    <A,B> :
    FTup2C0<A> >< Inverse<FTup2C0<A>>, B >< (A,B) as 
    |s,b|(s.0,b),
    |_,(_,b)|b
);

impl_bijective!(<A> : FTup2C0<A> ><Inverse);

/// `FTup2C1(b).call(a)` -> `(a,b)`
#[derive(Debug,Default,Clone, Copy)]
pub struct FTup2C1<A>(pub A);

impl_func!(
    <A,B> :
    FTup2C1<B> >< Inverse<FTup2C1<B>>, A >< (A,B) as 
    |s,a|(a,s.0),
    |_,(a,_)|a
);
impl_bijective!(<A> : FTup2C1<A> ><Inverse);
/// `(a,b)` -> `a`
#[derive(Debug,Default,Clone, Copy)]
pub struct Tup2Get0;

impl_func!(
    <A,B> : Tup2Get0, (A,B) > A as 
    |_,(a,_b)|a
);

/// `(a,b)` -> `b`
#[derive(Debug,Default,Clone, Copy)]
pub struct Tup2Get1;

impl_func!(
    <A,B> : Tup2Get1, (A,B) > B as
    |_,(_a,b)|b
);

#[derive(Debug,Default,Clone, Copy)]
pub struct Tup2Set0;

impl_func!(
    <A,B,N> : Tup2Set0, ((N,B),A) > (A,B) as 
    |_,((_,b),a)|(a,b)
);
#[derive(Debug,Default,Clone, Copy)]
pub struct Tup2Set1;

impl_func!(
    <A,B,N> : Tup2Set1, ((A,N),B) > (A,B) as 
    |_,((a,_),b)|(a,b)
);
#[cfg(test)]
mod tests{
    use frunk::hlist;

use crate::{chain::Chain, func::call, funcs::FAdd, hlist::HMapF, tuple::FTup2C0};

    #[test]
    fn test_curry() {
        let add_1=Chain( FTup2C0(1),FAdd );
        let nums=hlist![1,2,3,4];
        let h_map_add_1=HMapF(add_1);

        let add_nums=call(nums,h_map_add_1);

        assert_eq!(add_nums,hlist![2,3,4,5]);
        // let res=
        // let res=add.call(2);
        // assert_eq!(res,3);
    }
}