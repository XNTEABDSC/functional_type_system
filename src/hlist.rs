pub use frunk::{HList,HCons,HNil,hlist_pat,
    hlist::{self,Sculptor,Selector,Plucker},};

use crate::{func::{Func, TFunc, call}, new_type_func};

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

#[derive(Debug,Default,Clone, Copy)]
pub struct HMap;

impl<F> TFunc<(F,HNil)> for HMap {
    type Output=HNil;
}
impl<F> Func<(F,HNil)> for HMap {
    fn call(self,i:(F,HNil))->Self::Output {
        i.1
    }
}

impl<F,H,T,HO,TO> TFunc<(F,HCons<H,T>)> for HMap
where 
    HMap:TFunc<(F,T),Output = TO>,
    F:Clone+Func<H,Output = HO>
{
    type Output=HCons<HO,TO>;
}

impl<F,H,T,HO,TO> Func<(F,HCons<H,T>)> for HMap
where 
    HMap:Func<(F,T),Output = TO>,
    F:Clone+Func<H,Output = HO>
{
    fn call(self,(f,i):(F,HCons<H,T>))->Self::Output {
        h_cons(f.clone().call(i.head), self.call((f,i.tail)))
    }
}

#[derive(Debug,Default,Clone, Copy)]
pub struct HFoldLeft;

impl<F,I> TFunc<((F,HNil),I)> for HFoldLeft
{
    type Output=I;
}
impl<F,I> Func<((F,HNil),I)> for HFoldLeft
{
    fn call(self,i:((F,HNil),I))->Self::Output {
        i.1
    }
}

impl<F,I,H,T,I1,IO> TFunc<((F,HCons<H,T>),I)> for HFoldLeft 
where F:TFunc<(I,H),Output = I1>,
    HFoldLeft:TFunc<((F,T),I1),Output = IO>
{
    type Output = IO;
}

impl<F,I,H,T,I1,IO> Func<((F,HCons<H,T>),I)> for HFoldLeft 
where F:Func<(I,H),Output = I1>+Clone,
    HFoldLeft:Func<((F,T),I1),Output = IO>
{
    fn call(self,((f,l),i):((F,HCons<H,T>),I))->Self::Output {
        let i1=f.clone().call((i,l.head));
        call(((f,l.tail),i1), HFoldLeft)
    }
}

#[cfg(test)]
mod test{
    use frunk::hlist;

use crate::{func::Func, hlist::HMap, test_curry::FAdd1};

    #[test]
    fn test_hmap(){
        let h1=hlist![1,2,3];
        let add3 = FAdd1(3);
        let h2=HMap.call((add3,h1));
        assert_eq!(h2,hlist![4,5,6]);
    }
}