use crate::{func::{Func, TFunc, call}, impl_func, new_type, new_type_func, bijective::Bijective};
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
                <A,B,C> where {A:$trait<B,Output=C>}:
                [<F $trait>],(A,B) > C as 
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

macro_rules! bi_op_c {
    ($($trait:ident;)+)=>{
        $(bi_op_c!($trait);)+
    };
    
    ($trait:ident,$fname:ident)=>{
        paste!{
            bi_op_c!($trait,$fname,[<F $trait C>],[<F $trait C1> ]);
        }
    };
    ($trait:ident)=>{
        paste!{
            bi_op_c!($trait,[<$trait:lower>]);
        }
    };
    ($trait:ident,$fname:ident,$fsname:ident,$fscname:ident ) => {
        new_type!(
            pub $fscname<T>
        );
        new_type_func!(
            pub $fsname->$fscname
        );
        impl_func!(
        <A,B,C> where{A:$trait<B,Output=C>} : 
        $fscname<B>, A > C as
        |s,a|a.$fname (s.0)
        );
    };
}
// bi_op_c!(Add);
// bi_op_c!(Add add FAddC FAddC1);
bi_op_c!(
    Add;
    Sub;
    Mul;
    Div;
    Shl;
    Shr;
    Rem;
    BitAnd;
    BitOr;
    BitXor;
);

macro_rules! bi_op_bijective {
    ($at:ident >< $bt:ident) => {
        // bi_op_c!(
        //     $at;
        //     $bt;);
        paste!{
            impl<T> Bijective for [<F $at C1>]<T> {
                type Inverse=[<F $bt C1>]<T>;
                fn to_inverse(self)->Self::Inverse{
                    [<F $bt C1>](self.0)
                }
            }
            impl<T> Bijective for [<F $bt C1>]<T>{
                type Inverse=[<F $at C1>]<T>;
                fn to_inverse(self)->Self::Inverse{
                    [<F $at C1>](self.0)
                }
            }
        }
    };

    ( $($at:ident >< $bt:ident;)+)=>{
        $(bi_op_bijective!($at >< $bt);)+
    }
}
bi_op_bijective!(
    Add >< Sub;
    Mul >< Div;
    Shl >< Shr;
);

impl<T> Bijective for FBitXorC1<T> {
    type Inverse=Self;

    fn to_inverse(self)->Self::Inverse {
        self
    }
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
                <A,B> where {A:$trait<B>} :
                [<F $trait>],(&mut A,B)>() as 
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
#[derive(Debug,Default,Clone, Copy)]
pub struct FPhantom2;

impl_func!(
<T> : FPhantom >< FPhantom2,
T >< PhantomData<T> as
|_,_|PhantomData::default()
);

#[derive(Debug,Default,Clone, Copy)]
pub struct FIdent;

impl_func!{
<T> :
FIdent,T > T as
|_,a|a,
}

#[cfg(test)]
mod tests{
    use crate::{func::Func, funcs::{FAdd, FAddAssign, FAddC1}, bijective::{FuncToInverse, Bijective}};

    #[test]
    fn test() {
        // let f=FAdd;
        assert_eq!(FAdd.call((1,2)),3);
        let mut a=1;
        FAddAssign.call((&mut a,2));
        assert_eq!(a,3);
    }

    #[test]
    fn test_bi(){
        let add_3=FAddC1(3);
        let a=1;
        let b=add_3.call(a);
        assert_eq!(b,3);
        let sub_3=add_3.to_inverse();
        let c=sub_3.call(b);
        assert_eq!(c,1);
        let d=inv_call(sub_3, c);
        assert_eq!(d,3);
    }

    fn inv_call<F,I,O>(f:F,o:O)->I
    where F:FuncToInverse<I,Inverse:Func<O,Output = I>>
    {
        f.to_inverse().call(o)
    }
}

// pub struct FAdd;
// impl_func!(
//     <A,B,C> {where A:Add<B,Output=C>}
//     for FAdd:
//     (A,B) > C,
//     |_,(a,b)|a.add(b)
// );