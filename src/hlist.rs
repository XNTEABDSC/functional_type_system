pub use frunk::{HList,HCons,HNil,hlist_pat,
    hlist::{self,Sculptor,Selector,Plucker},};

use crate::{bijective::Bijective, func::{Func, TFunc, call}, func_impl_func, impl_bijective, new_type, new_type_func};

/// Takes an element and an Hlist and returns another one with
/// the element prepended to the original list. The original list
/// is consumed
///
/// # Examples
///
/// ```
/// # extern crate frunk; fn main() {
/// use frunk::hlist::{HNil, h_cons};
///
/// let h_list = h_cons("what", h_cons(1.23f32, HNil));
/// let (h1, h2) = h_list.into_tuple2();
/// assert_eq!(h1, "what");
/// assert_eq!(h2, 1.23f32);
/// # }
/// ```
pub fn h_cons<H, T>(h: H, tail: T) -> HCons<H, T> {
    HCons { head: h, tail }
}

// pub trait HMap<F> {
//     type Output;
//     fn map(self,f:F)->Self::Output;
// }

// impl<F> HMap<F> for HNil{
//     type Output=HNil;

//     fn map(self,_f:F)->Self::Output {
//         HNil
//     }
// }

// impl<F,H,T,HO,TO> HMap<F> for HCons<H,T>
// where T:HMap<F,Output = TO>,
//     F:Clone+Func<H,Output = HO>
// {
//     type Output=HCons<HO,TO>;

//     fn map(self,f:F)->Self::Output {
//         h_cons(f.clone().call(self.head), self.tail.map(f))
//     }
// }
// #[derive(Debug,Default,Clone, Copy)]
// pub struct HMapF<F>(pub F);
// new_type_func!(pub HMap -> HMapF);

// #[derive(Debug,Default,Clone, Copy)]
// pub struct HMap;

// impl<F> TFunc<(F,HNil)> for HMap {
//     type Output=HNil;
// }
// impl<F> Func<(F,HNil)> for HMap {
//     fn call(self,i:(F,HNil))->Self::Output {
//         i.1
//     }
// }

// impl<F,H,T,HO,TO> TFunc<(F,HCons<H,T>)> for HMap
// where 
//     HMap:TFunc<(F,T),Output = TO>,
//     F:Clone+Func<H,Output = HO>
// {
//     type Output=HCons<HO,TO>;
// }

// impl<F,H,T,HO,TO> Func<(F,HCons<H,T>)> for HMap
// where 
//     HMap:Func<(F,T),Output = TO>,
//     F:Clone+Func<H,Output = HO>
// {
//     fn call(self,(f,i):(F,HCons<H,T>))->Self::Output {
//         h_cons(f.clone().call(i.head), self.call((f,i.tail)))
//     }
// }


#[derive(Debug,Default,Clone, Copy)]
pub struct HMapF<F>(pub F);

new_type_func!(pub HMap -> HMapF);

impl<F> TFunc<HNil> for HMapF<F> {
    type Output=HNil;
}
impl<F> Func<HNil> for HMapF<F> {
    fn call(self,i:HNil)->Self::Output {
        i
    }
}

impl<F,H,T,HO,TO> TFunc<HCons<H,T>> for HMapF<F>
where 
    HMapF<F>:TFunc<T,Output = TO>,
    F:Clone+TFunc<H,Output = HO>
{
    type Output=HCons<HO,TO>;
}

impl<F,H,T,HO,TO> Func<HCons<H,T>> for HMapF<F>
where 
    HMapF<F>:Func<T,Output = TO>,
    F:Clone+Func<H,Output = HO>
{
    fn call(self,i:HCons<H,T>)->Self::Output {
        let f=&self.0;
        h_cons(f.clone().call(i.head), self.call(i.tail))
    }
}

impl <F, FB>crate::bijective::Bijective for HMapF<F>
where 
    F: Bijective<Inverse = FB>,
    FB:Bijective<Inverse = F>
{
    type Inverse = HMapF<FB> ;
    fn to_inverse(self) -> Self::Inverse {
        HMapF(self.0.to_inverse())
    }
}

// impl<F> BiTFunc<HNil> for HMapF<F> {
//     type Input = HNil;
// }
// impl<F> BiFunc<HNil> for HMapF<F> {
//     fn inv_call(self,i:HNil)->Self::Output {
//         i
//     }
// }
// impl<F,H,T,HO,TO> BiTFunc<HCons<HO,TO>> for HMapF<F>
// where 
//     HMapF<F>:BiTFunc<TO,Input = T>,
//     F:Clone+BiTFunc<HO,Input = H>
// {
//     type Input = HCons<H,T>;
// }
// impl<F,H,T,HO,TO> BiFunc<HCons<HO,TO>> for HMapF<F>
// where 
//     HMapF<F>:BiFunc<TO,Input = T>,
//     F:Clone+BiFunc<HO,Input = H>
// {
//     fn inv_call(self,i:HCons<HO,TO>)->Self::Input {
//         let f=&self.0;
//         h_cons(f.clone().inv_call(i.head), self.inv_call(i.tail))
//     }
// }

#[derive(Debug,Default,Clone, Copy)]
pub struct HFoldLeftF<F>(pub F);
new_type_func!(pub HFoldLeft -> HMapF);

impl<F,I> TFunc<(I,HNil)> for HFoldLeftF<F>
{
    type Output=I;
}
impl<F,I> Func<(I,HNil)> for HFoldLeftF<F>
{
    fn call(self,i:(I,HNil))->Self::Output {
        i.0
    }
}

impl<F,I,H,T,I1,IO> TFunc<(I,HCons<H,T>)> for HFoldLeftF<F>
where F:TFunc<(I,H),Output = I1>,
    HFoldLeftF<F>:TFunc<(I1,T),Output = IO>
{
    type Output = IO;
}

impl<F,I,H,T,I1,IO> Func<(I,HCons<H,T>)> for HFoldLeftF<F>
where F:Func<(I,H),Output = I1>+Clone,
    HFoldLeftF<F>:Func<(I1,T),Output = IO>
{
    fn call(self,(i,HCons { head:h, tail:t }):(I,HCons<H,T>))->Self::Output {
        let i1=self.0.clone().call((i,h));
        call((i1,t), self)
    }
}

// #[derive(Debug,Default,Clone, Copy)]
// pub struct HFoldRight;

// impl<F,I> TFunc<(F,(I,HNil))> for HFoldRight
// {
//     type Output=I;
// }
// impl<F,I> Func<(F,(I,HNil))> for HFoldRight
// {
//     fn call(self,i:(F,(I,HNil)))->Self::Output {
//         i.1.0
//     }
// }

// impl<F,I,H,T,I1,IO> TFunc<(F,(I,HCons<H,T>))> for HFoldRight 
// where HFoldRight:TFunc<(F,(I,T)),Output = I1>,
//     F:TFunc<(I1,H),Output = IO>
// {
//     type Output = IO;
// }

// impl<F,I,H,T,I1,IO> Func<(F,(I,HCons<H,T>))> for HFoldRight 
// where HFoldRight:Func<(F,(I,T)),Output = I1>,
//     F:Func<(I1,H),Output = IO>+Clone
// {
//     fn call(self,(f,(i,l)):(F,(I,HCons<H,T>)))->Self::Output {
//         let i1=call((f.clone(),(i,l.tail)), HFoldRight);
//         call((i1,l.head),f)
//     }
// }
#[derive(Debug,Default,Clone, Copy)]
pub struct HFoldRightF<F>(pub F);
new_type_func!(pub HFoldRight -> HFoldRightF);

func_impl_func!(
    <F,I>
    HFoldRightF<F>,
    (I,HNil) as
    (i,_)
    =>{
    }
    I as i
);
func_impl_func!(
    <F,I,H,T,I1,IO>
    where{F:Clone}
    HFoldRightF<F> as s,
    (I,HCons<H,T>              ) as
    (i,HCons { head:h, tail:t })
    =>{
        HFoldRightF<F> , (I,T) => I1 as 
        s.clone()      , (i,t) => i1,
        F  ,(I1,H) => IO as 
        s.0,(i1,h) => io,
    }
    IO as io
);

// func_impl_func!(
//     <F,I,H,T,I1,IO>
//     where{F:Clone}
//     HFoldRightF<F> as s,
//     (I,HCons<H,T>              ) as
//     (i,HCons { head:h, tail:t })
//     =>{
//         HFoldRightF<F> as s.clone() , (I,T) as (i,t)=> I1 as i1,
//         F as s.0 ,(I1,H) as (i1,h)=> IO as io,
//     }
//     IO as io
// );

// func_impl_func!(
//     <F,I,H,T,I1,IO>
//     HFoldRightF<F>:
// );

#[cfg(test)]
mod test{
    use frunk::hlist;

use crate::{chain::Chain, func::{Func, call}, funcs::FAdd, hlist::{HFoldLeftF, HMapF}, tuple::{FTup2C0, FTup2C1}};

    #[test]
    fn test_hmap(){
        let h1=hlist![1,2,3];
        let add3 = Chain(FTup2C1(3),FAdd);
        let h_m_add3=HMapF(add3);
        let h2=call(h1,h_m_add3);
        assert_eq!(h2,hlist![4,5,6]);

        // let hsum=Chain()
        // let sum_h2=call((FAdd,(0,h2)), HFoldLeftF);
        let h_sum=Chain(FTup2C0(0),HFoldLeftF(FAdd));
        let sum_h2=h_sum.call(h2);
        assert_eq!(sum_h2,15);


    }
}