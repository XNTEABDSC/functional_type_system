//! We use tuple param instead of currying because name is required for each 

use crate::{impl_func, new_type_func};

#[derive(Debug,Default,Clone, Copy)]
pub struct TupleSwap;

// impl_func!( <A,B> for TupleSwap : ( (A,B) ) <-> ((B,A)));
impl_func!(
    <A,B> for
    TupleSwap : (A,B) >< (B,A),
    |_,(a,b)|(b,a),
    |_,(b,a)|(a,b)
);

new_type_func!(pub FTuple2 -> FTuple2C1);

#[derive(Debug,Default,Clone, Copy)]
pub struct FTuple2C1<A>(pub A);

impl_func!(
    <A,B> for 
    FTuple2C1<A>: B > (A,B),
    |s,b|(s.0,b)
);

#[derive(Debug,Default,Clone, Copy)]
pub struct Tuple2Get0;

impl_func!(
    <A,B> for Tuple2Get0:
    (A,B) > A,
    |_,(a,_b)|a
);
#[derive(Debug,Default,Clone, Copy)]
pub struct Tuple2Get1;

impl_func!(
    <A,B> for Tuple2Get1:
    (A,B) > B,
    |_,(_a,b)|b
);

#[derive(Debug,Default,Clone, Copy)]
pub struct Tuple2Set0;

impl_func!(
    <A,B,N> for Tuple2Set0:
    ((N,B),A) > (A,B),
    |_,((_,b),a)|(a,b)
);
#[derive(Debug,Default,Clone, Copy)]
pub struct Tuple2Set1;

impl_func!(
    <A,B,N> for Tuple2Set1:
    ((A,N),B) > (A,B),
    |_,((a,_),b)|(a,b)
);