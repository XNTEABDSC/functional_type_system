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

new_type!(
    #[doc="impl for Inverse<YourType> if you dont want a new type"]
    pub Inverse<F>);
new_type!(pub FToInverse);


/**

*/
#[macro_export]
macro_rules! impl_bijective {
    ($(<$($g:tt),+>)? $(where { $($where:tt)+ })? : $fa:ty >< $fb:ty as $a2b:expr, $b2a:expr) => {

impl $(<$($g),+>)? $crate::bijective::Bijective for $fa
	$(where $($where)+)?
{
    type Inverse=$fb;
    fn to_inverse(self)->Self::Inverse{
        let f=$crate::utils::type_hint_fn_once_1::<$fa,$fb,_>($a2b);
        f(self)
    }
}
impl $(<$($g),+>)? $crate::bijective::Bijective for $fb
	$(where $($where)+)?
{
    type Inverse=$fa;
     fn to_inverse(self)->Self::Inverse{
        let f=$crate::utils::type_hint_fn_once_1::<$fb,$fa,_>($b2a);
        f(self)
     }
}
    };

    ($(<$($g:tt),+>)? $(where { $($where:tt)+ })? : $fa:ty ><) => {
impl $(<$($g),+>)? $crate::bijective::Bijective for $fa
	$(where $($where)+)?
{
    type Inverse=$fa;
    fn to_inverse(self)->Self::Inverse{
        self
    }
}
    };

    ($(<$($g:tt),+>)? $(where { $($where:tt)+ })? : $fa:ty >< Inverse)=>{
        $crate::impl_bijective!{
            $(<$($g),+>)? $(where {$($where)+})? : $fa >< $crate::bijective::Inverse<$fa> as |a|$crate::bijective::Inverse(a), |b|b.0
        }
    }
}

impl_func!(<F,FI> where{F:Bijective<Inverse = FI>,FI:Bijective<Inverse = F>}: FToInverse, F>FI as |_,f|f.to_inverse());
impl_bijective!(:FToInverse ><);