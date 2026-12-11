use crate::{func::{Func, TFunc}, impl_func, new_type};



pub trait Bijective
where Self::Inverse:Bijective<Inverse = Self>
{
    type Inverse:Bijective<Inverse = Self>;
    fn to_inverse(self)->Self::Inverse;
}

pub trait TFuncToInverse<I>:TFunc<I>+Bijective<Inverse :TFunc< <Self as TFunc<I>>::Output,Output = I > >
{
    
}

impl<I,T> TFuncToInverse<I> for T
where T:TFunc<I>+Bijective<Inverse :TFunc< <Self as TFunc<I>>::Output,Output = I > >
{
    
}

pub trait FuncToInverse<I>:TFuncToInverse<I> + Func<I>+Bijective<Inverse :Func< <Self as TFunc<I>>::Output,Output = I > >
{
    
}

impl<I,T> FuncToInverse<I> for T
where T:TFuncToInverse<I> + Func<I>+Bijective<Inverse :Func< <Self as TFunc<I>>::Output,Output = I > >
{
    
}

new_type!(pub FToBijective);

impl_func!(<F,FI> where{F:Bijective<Inverse = FI>,FI:Bijective<Inverse = F>} for FToBijective: F><FI,|_,f|f.to_inverse(),|_,fi|fi.to_inverse());