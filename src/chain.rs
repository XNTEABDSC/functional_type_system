use crate::{func::{BiFunc, BiTFunc, Func, TFunc}, new_type_func_2};

#[derive(Debug,Default,Clone, Copy)]
pub struct Chain<P,Q>(pub P,pub Q);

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
impl<P,Q,A,B,C> BiTFunc<C> for Chain<P,Q> 
where Q:BiTFunc<C,Input = B>,
    P:BiTFunc<B,Input = A>
{
    type Input = A;
}
impl<P,Q,A,B,C> BiFunc<C> for Chain<P,Q> 
where Q:BiFunc<C,Input = B>,
    P:BiFunc<B,Input = A>
{
    fn inv_call(self,o:Self::Output)->Self::Input {
        self.0.inv_call(self.1.inv_call(o))
    }
}

new_type_func_2!(pub FChain -> Chain);


// impl_func!(
//     <P,Q,A,B,C> where
//     for
// )