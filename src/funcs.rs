use crate::impl_func;
use std::ops::*;
use paste::paste;

macro_rules! bi_ops {
    ($trait:ident,$fname:ident ) => {
        paste!{
            #[doc = concat!(
                "[`Func`][functional_type_system::func::Func] for [`",stringify!($trait),"`]"
            )]
            #[derive(Debug,Default,Clone, Copy)]
            pub struct [<F $trait>];
            
            impl_func!(
                <A,B,C> {where A:$trait<B,Output=C>}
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