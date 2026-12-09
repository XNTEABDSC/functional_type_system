use std::ops::Add;

use crate::func::{Func, TFunc};

#[derive(Debug,Default,Clone, Copy)]
pub struct FAdd;

#[derive(Debug,Default,Clone, Copy)]
pub struct FAdd1<A>(pub A);

impl<A> TFunc<A> for FAdd {
    type Output=FAdd1<A>;
}

impl<A> Func<A> for FAdd {
    fn call(self,i:A)->Self::Output {
        FAdd1(i)
    }
}

impl<A,B,C> TFunc<B> for FAdd1<A>
where A:Add<B,Output = C>
{
    type Output=C;
}

impl<A,B,C> Func<B> for FAdd1<A>
where A:Add<B,Output = C>
{
    fn call(self,i:B)->Self::Output {
        self.0+i
    }
}


macro_rules! new_func_curry {
    () => {
        
    };
}