use crate::{func::{Func, TFunc, call}, impl_func};
use std::{marker::PhantomData, ops::*};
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

macro_rules! bi_op {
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
        paste!{ bi_op!($trait, [<$trait:lower >]); }
    };
    ( $trait:ident,$fname:ident;)=>{
        bi_op!($trait,$fname);
    };
    ( $trait:ident;)=>{
        bi_op!($trait);
    };
    ( $($trait:ident,$fname:ident;)+ )=>{
        $(bi_op!($trait,$fname);)+
    };
    ( $($trait:ident;)+)=>{
        $(bi_op!($trait);)+
    };
}
// bi_ops!(Add);
// impl std::ops:: for () {
    
// }
bi_op!(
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



macro_rules! bi_op_assign {
    ($trait:ident,$fname:ident ) => {
        paste!{
            #[doc = concat!(
                "[`Func`][functional_type_system::func::Func] for [`",stringify!($trait),"`]"
            )]
            #[derive(Debug,Default,Clone, Copy)]
            pub struct [<F $trait>];
            
            impl_func!(
                <A,B> where {A:$trait<B>}
                for [<F $trait>]:
                (&mut A,B)>(),
                |_,(a,b)|a.$fname(b)
            );
        }
    };
    ($trait:ident)=>{
        paste!{ bi_op_assign!($trait, [<$trait:snake >]); }
    };
    ( $trait:ident,$fname:ident;)=>{
        bi_op_assign!($trait,$fname);
    };
    ( $trait:ident;)=>{
        bi_op_assign!($trait);
    };
    ( $($trait:ident,$fname:ident;)+ )=>{
        $(bi_op_assign!($trait,$fname);)+
    };
    ( $($trait:ident;)+ )=>{
        $(bi_op_assign!($trait);)+
    }
}

bi_op_assign!(
    AddAssign;
    SubAssign;
    MulAssign;
    DivAssign;
    RemAssign;
    ShlAssign;
    ShrAssign;
);
bi_op_assign!(
    BitAndAssign,bitand_assign;
    BitOrAssign,bitor_assign;
    BitXorAssign,bitxor_assign;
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
    use crate::{func::Func, funcs::{FAdd, FAddAssign}};

    #[test]
    fn test() {
        // let f=FAdd;
        assert_eq!(FAdd.call((1,2)),3);
        let mut a=1;
        FAddAssign.call((&mut a,2));
        assert_eq!(a,3);
    }
}

// pub struct FAdd;
// impl_func!(
//     <A,B,C> {where A:Add<B,Output=C>}
//     for FAdd:
//     (A,B) > C,
//     |_,(a,b)|a.add(b)
// );