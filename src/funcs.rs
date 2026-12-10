use crate::{func::{Func, TFunc, call}, impl_func};
use std::{marker::PhantomData, ops::*};
use frunk::hlist;
use paste::paste;
#[derive(Debug,Default,Clone, Copy)]
pub struct FCall;
impl<F,I,O> TFunc<(I,F)> for FCall
where F:TFunc<I,Output = O>
{
    type Output=O;
}
impl<F,I,O> Func<(I,F)> for FCall
where F:Func<I,Output = O>
{
    fn call(self,(i,f):(I,F))->Self::Output {
        call(i, f)
    }
}

macro_rules! bi_ops {
    ($trait:ident,$fname:ident ) => {
        paste!{
            #[doc = concat!(
                "[`Func`][functional_type_system::func::Func] for [`",stringify!($trait),"`]"
            )]
            #[derive(Debug,Default,Clone, Copy)]
            pub struct [<F $trait>];
            
            impl_func!(
                <A,B,C> where {A:$trait<B,Output=C>}
                for [<F $trait>]:
                (A,B) > C,
                |_,(a,b)|a.$fname(b)
            );
        }
    };
    ($trait:ident)=>{
        paste!{ bi_ops!($trait, [<$trait:lower >]); }
    };
    ( $trait:ident,$fname:ident;)=>{
        bi_ops!($trait,$fname);
    };
    ( $trait:ident;)=>{
        bi_ops!($trait);
    };
    ( $trait:ident,$fname:ident; $($them:tt)* )=>{
        bi_ops!($trait,$fname);
        bi_ops!( $($them)* );
    };
    ( $trait:ident; $($them:tt)* )=>{
        bi_ops!($trait);
        bi_ops!( $($them)* );
    }
}
// bi_ops!(Add);
// impl std::ops:: for () {
    
// }
bi_ops!(
    Add;
    Sub;
    Mul;
    Div;
    Rem;
    Shl;
    Shr;
    BitAnd;
    BitOr;
    BitXor;
);

#[derive(Debug,Default,Clone, Copy)]
pub struct FPhantom;
impl_func!(
<T> for FPhantom:
T >< PhantomData<T>,
|_,_|PhantomData::default()
);
#[derive(Debug,Default,Clone, Copy)]
pub struct FIdent;
impl_func!{
<T> for FIdent:
T >< T,
|_,a|a,
|_,a|a,
}



#[cfg(test)]
mod tests{
    use crate::{func::Func, funcs::FAdd};

    #[test]
    fn test() {
        // let f=FAdd;
        assert_eq!(FAdd.call((1,2)),3);
    }
}

// pub struct FAdd;
// impl_func!(
//     <A,B,C> {where A:Add<B,Output=C>}
//     for FAdd:
//     (A,B) > C,
//     |_,(a,b)|a.add(b)
// );