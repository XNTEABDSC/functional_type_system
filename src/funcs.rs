use crate::impl_func;



macro_rules! bi_ops {
    ($trait:ident) => {
paste!{
    #[doc = concat!(
		"[`Func`][functional_type_system::func::Func] for [`",stringify!($trait),"`]"
	)]
    #[derive(Debug,Default,Clone, Copy)]
    pub struct [<F $trait>];
    
    
}
    };
}

pub struct FAdd;
// impl_func!(<A,B,C>{where A:Add<B,Output=C>}for FAdd:);