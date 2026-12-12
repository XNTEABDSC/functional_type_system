use crate::{bijective::{Bijective, FToInverse, Inverse}, func::{Func, TFunc, call}, func_impl_func, funcs::FCall, hlist::{HFoldLeftF, HFoldRightF, HMapF}, impl_bijective, new_type, new_type_func, new_type_func_2};

// #[derive(Debug,Default,Clone, Copy,PartialEq, Eq, PartialOrd, Ord)]
// #[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
// pub struct Chain<P,Q>(pub P,pub Q);

new_type!(#[doc="Chain 2 func together. Call P then Q"]pub Chain<P,Q>);
new_type_func_2!(pub FChain -> Chain);

impl<P,Q,A,B,C> TFunc<A> for Chain<P,Q> 
where P:TFunc<A,Output = B>,
    Q:TFunc<B,Output = C>
{
    type Output=C;
}
impl<P,Q,A,B,C> Func<A> for Chain<P,Q> 
where P:Func<A,Output = B>,
    Q:Func<B,Output = C>
{
    fn call(self,i:A)->Self::Output {
        self.1.call(self.0.call(i))
    }
}
// impl<P,Q,A,B,C> BiTFunc<C> for Chain<P,Q> 
// where Q:BiTFunc<C,Input = B>,
//     P:BiTFunc<B,Input = A>
// {
//     type Input = A;
// }
// impl<P,Q,A,B,C> BiFunc<C> for Chain<P,Q> 
// where Q:BiFunc<C,Input = B>,
//     P:BiFunc<B,Input = A>
// {
//     fn inv_call(self,o:Self::Output)->Self::Input {
//         self.0.inv_call(self.1.inv_call(o))
//     }
// }

impl<P,Q,PI,QI> Bijective for Chain<P,Q>
where P:Bijective<Inverse = PI>,Q:Bijective<Inverse = QI>,
    PI:Bijective<Inverse = P>,QI:Bijective<Inverse = Q>
{
    type Inverse=Chain<QI,PI>;

    fn to_inverse(self)->Self::Inverse {
        Chain(self.1.to_inverse(),self.0.to_inverse())
    }
}

new_type!(#[doc="Chain hlist of func together. Call left to right"]pub HChain<H>);
new_type_func!(pub FHChain -> HChain);

func_impl_func!(
<H,I,O>
HChain<H> as s,
I as i =>{
    HFoldLeftF<FCall>, (I,H  ) => O as 
    HFoldLeftF(FCall), (i,s.0) => o,
}
O as o
);

func_impl_func!(
<H,I,O,HMI>
Inverse<HChain<H>> as s,
O as o =>{
    HMapF<FToInverse>, H       => HMI as 
    HMapF(FToInverse), (s.0.0) => hmi,
    HFoldRightF<FCall>, (O,HMI) => I as 
    HFoldRightF(FCall), (o,hmi) => i,
}
I as i
);

// use Inverse instead of transforming [`HChain`] is because reversing a hlist might be costy.
impl_bijective!(
    <H>:
    HChain<H> >< Inverse
);

// impl<H,I,O,HR> BiTFunc<O> for HChain<H>
// where HChain<H>:TFunc<I,Output = O>,
//     HMapF<FInverse>:TFunc<H,Output = HR>,
//     HFoldRightF<FCall>:TFunc<(O,HR),Output = I>
// {
//     type Input = I;
// }

// impl<H,I,O,HR> BiFunc<O> for HChain<H>
// where HChain<H>:Func<I,Output = O>,
//     HMapF<FInverse>:Func<H,Output = HR>,
//     HFoldRightF<FCall>:Func<(O,HR),Output = I>
// {
//     fn inv_call(self,o:Self::Output)->Self::Input {
//         let hr=call(self.0, HMapF(FInverse));
//         HFoldRightF(FCall).call((o,hr))
//     }
// }

// impl<H,I,O> BiTFunc<O> for HChain<H>
// where 
// {
//     type Input=I;
// }

#[cfg(test)]
mod tests{
    use frunk::hlist;

use crate::{funcs::{FAdd, FAddC1, FMul, FMulC1}, tuple::FTup2C1};

use super::*;
    #[test]
    fn test_h_chain(){
        let add_by_3=FAddC1(3);
        let mul_by_2=FMulC1(2);
        let add_by_4=FAddC1(4);
        let fns=HChain(hlist![add_by_3,mul_by_2,add_by_4]);

        let i=2;
        let o=fns.call(i);
        assert_eq!(o,(i+3)*2+4);

        let fns_inv=fns.to_inverse();

        let i2=fns_inv.call(o);
        assert_eq!(i2,i);
        
    }
}
// impl_func!(
//     <P,Q,A,B,C> where
//     for
// )