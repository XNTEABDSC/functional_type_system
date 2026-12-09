use crate::new_type_func;

pub trait Functor<F> {
    type Output;
    fn fmap(self,f:F)->Self::Output;
}


pub struct FMapF<F>(pub F);

new_type_func!(pub FMap -> FMapF);

