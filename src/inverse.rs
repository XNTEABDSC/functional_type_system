use crate::{func::{BiFunc, BiTFunc, Func, TFunc}, new_type_func};


#[derive(Debug,Default,Clone, Copy)]
pub struct Inverse<F>(pub F);
new_type_func!(pub FInverse -> Inverse);

impl<F,I,O> TFunc<I> for Inverse<F>
where F:BiTFunc<I,Input = O>
{
    type Output=O;
}
impl<F,I,O> Func<I> for Inverse<F>
where F:BiFunc<I,Input = O>
{
    fn call(self,i:I)->O{self.0.inv_call(i)}
}

impl<F,I,O> BiTFunc<O> for Inverse<F>
where F:BiTFunc<I,Input = O>+TFunc<O,Output = I>
{
    type Input =I;
}
impl<F,I,O> BiFunc<O> for Inverse<F>
where F:BiFunc<I,Input = O>+Func<O,Output = I>
{
    fn inv_call(self,o:Self::Output)->Self::Input {
        self.0.call(o)
    }
}