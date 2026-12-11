//! if we use [`Func`][functional_type_system::func::Func] to represent most things
//! 
//! then we can impl funcs easily by applying


/// one impl block for [`func_impl_func`]
#[macro_export]
macro_rules! func_impl_func_block{
    {
        < $($t_ps:tt),+ >
        $(where { $($where:tt)+ })?
        $impl_fn_name:ty $(as $impl_self:pat)?,
        $f_i:ty as $p_i:pat =>
        {
            // $($for_tt:tt)*
            $(
                $t_for_f:ty, $t_for_i:ty => $t_for_o:ty as
                $v_for_f:expr, $v_for_i:expr => $v_for_o:pat,
            )*
        }
        $f_o:ty as $p_o:expr
    }=>{

        impl< $($t_ps),+ > $crate::func::Func<$f_i> for $impl_fn_name
        where 
            $( $t_for_f:$crate::func::Func<$t_for_i,Output = $t_for_o> ,)*
            // $crate::func_impl_func_for!(where Func $($for_tt)* )
            $( $($where)+ )?
        {
            fn call(self, $p_i : $f_i )->Self::Output{
                $(let $impl_self = self ;)?
                // $crate::func_impl_func_for!(expr Func $($for_tt)* )
                $(let $v_for_o = $crate::func::call($v_for_i,$v_for_f)  ;)*
                return $p_o;
            }
        }
    };

    {
        < $($t_ps:tt),+ >
        $(where { $($where:tt)+ })?
        $impl_fn_name:ty,
        $f_i:ty=>
        {
            $( 
                $t_for_f:ty, $t_for_i:ty => $t_for_o:ty,
            )*
        }
        $f_o:ty
    }=>{
        impl< $($t_ps),+ > $crate::func::TFunc<$f_i> for $impl_fn_name
        where 
            $( $t_for_f:$crate::func::TFunc<$t_for_i,Output = $t_for_o> ,)*
            $( $($where)+ )?
        {
            type Output = $f_o;
        }

    };

    {
        < $($t_ps:tt),+ >
        $(where { $($where:tt)+ })?
        $impl_fn_name:ty,
        $f_i:ty =><
        {
            $( 
                $t_for_f:ty, $t_for_i:ty =>< $t_for_o:ty,
            )*
        }
        $f_o:ty
    }=>{

        impl< $($t_ps),+ > $crate::func::BiTFunc<$f_o> for $impl_fn_name
        where 
            $( $t_for_f:$crate::func::BiTFunc<$t_for_o,Input = $t_for_i> ,)*
            $( $($where)+ )?
        {
            type Input=$f_i;
        }
    };
}


/**
impl [`Func`][crate::func::Func] by Funcs and patterns

(I know syntax is weird but they are the only posssible after expr, pat and ty)

# Examples

```
# use functional_type_system::hlist::{HCons,HNil};
# use functional_type_system::func_impl_func;
#[derive(Debug,Default,Clone, Copy)]
pub struct HFoldRightF<F>(pub F);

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
```
*/

#[macro_export]        
macro_rules! func_impl_func{
    {
        < $($t_ps:tt),+ >
        $(where { $($where:tt)+ })?
        $impl_fn_name:ty $(as $impl_self:pat)?,
        $f_i:ty as $p_i:pat =>
        {
        $(
            $t_for_f:ty as $v_for_f:expr, $t_for_i:ty as $v_for_i:expr => $t_for_o:ty as $v_for_o:pat,
        )*
        }
        $f_o:ty as $p_o:expr
    }=>{
        
        $crate::func_impl_func!(
            < $($t_ps),+ >
            $(where { $($where)+ })?
            $impl_fn_name,
            $f_i =>
            {
                $( 
                    $t_for_f, $t_for_i => $t_for_o,
                )*
            }
            $f_o
        );

        $crate::func_impl_func_block!(
            < $($t_ps),+ >
            $(where { $($where)+ })?
            $impl_fn_name $(as $impl_self)?,
            $f_i as $p_i =>
            {
            $(
                $t_for_f, $t_for_i => $t_for_o as
                $v_for_f, $v_for_i => $v_for_o,
            )*
            }
            $f_o as $p_o
        );
    };
    {
        < $($t_ps:tt),+ >
        $(where { $($where:tt)+ })?
        $impl_fn_name:ty $(as $impl_self:pat)?,
        $f_i:ty as $p_i:pat =>
        {
        $(
            $t_for_f:ty, $t_for_i:ty => $t_for_o:ty as
            $v_for_f:expr, $v_for_i:expr => $v_for_o:pat,
        )*
        }
        $f_o:ty as $p_o:expr
    }=>{
        
        $crate::func_impl_func!(
            < $($t_ps),+ >
            $(where { $($where)+ })?
            $impl_fn_name,
            $f_i =>
            {
                $( 
                    $t_for_f, $t_for_i => $t_for_o,
                )*
            }
            $f_o
        );

        $crate::func_impl_func_block!(
            < $($t_ps),+ >
            $(where { $($where)+ })?
            $impl_fn_name $(as $impl_self)?,
            $f_i as $p_i =>
            {
            $(
                $t_for_f, $t_for_i => $t_for_o as
                $v_for_f, $v_for_i => $v_for_o,
            )*
            }
            $f_o as $p_o
        );
    };

    {
        < $($t_ps:tt),+ >
        $(where { $($where:tt)+ })?
        $impl_fn_name:ty,
        $f_i:ty=>
        {
            $( 
                $t_for_f:ty, $t_for_i:ty => $t_for_o:ty,
            )*
        }
        $f_o:ty
    }=>{
        $crate::func_impl_func_block!{
            < $($t_ps),+ >
            $(where { $($where)+ })?
            $impl_fn_name,
            $f_i=>
            {
                $( 
                    $t_for_f, $t_for_i => $t_for_o,
                )*
            }
            $f_o
        }
    };

    {
        < $($t_ps:tt),+ >
        $(where { $($where:tt)+ })?
        $impl_fn_name:ty,
        $f_i:ty =><
        {
            $( 
                $t_for_f:ty, $t_for_i:ty =>< $t_for_o:ty,
            )*
        }
        $f_o:ty
    }=>{
        $crate::func_impl_func!(
            < $($t_ps),+ >
            $(where { $($where)+ })?
            $impl_fn_name,
            $f_i =>
            {
                $( 
                    $t_for_f, $t_for_i => $t_for_o,
                )*
            }
            $f_o
        );
        $crate::func_impl_func_block!{
            < $($t_ps),+ >
            $(where { $($where)+ })?
            $impl_fn_name,
            $f_i =><
            {
                $( 
                    $t_for_f, $t_for_i =>< $t_for_o,
                )*
            }
            $f_o
        }
    };
}

#[macro_export]
macro_rules! func_impl_func_expr {
    ($v_for_f:expr, $v_for_i:expr, $v_for_o:pat)=>{
        let $v_for_o = $crate::func::call($v_for_i,$v_for_f);
    };
    ()=>{};
    ( 
        $t_for_f:ty, $t_for_i:ty => $t_for_o:ty as
        $v_for_f:expr, $v_for_i:expr => $v_for_o:pat,
        $($then:tt)*) => 
    {
        $crate::func_impl_func_for!{$v_for_f, $v_for_i, $v_for_o}
        $crate::func_impl_func_for!($($then)*)
    };
    ( 
        $t_for_f:ty as $v_for_f:expr, $t_for_i:ty as $v_for_i:expr => $t_for_o:ty as $v_for_o:pat ,
        $($then:tt)*) => 
    {
        $crate::func_impl_func_for!{$v_for_f, $v_for_i, $v_for_o}
        $crate::func_impl_func_for!($($then)*)
    };
}

#[macro_export]
macro_rules! func_impl_func_expr_inv {
    ($v_for_f:expr, $v_for_i:expr, $v_for_o:pat)=>{
        let $v_for_i = $crate::func::inv_call($v_for_o,$v_for_f);
    };
    ()=>{};
    ( 
        $t_for_f:ty, $t_for_i:ty =>< $t_for_o:ty as
        $v_for_f:expr, $v_for_i:expr =>< $v_for_o:pat,
        $($then:tt)*) => 
    {
        $crate::func_impl_func_for!($($then)*)
        $crate::func_impl_func_for!{$v_for_f, $v_for_i, $v_for_o}
    };
    ( 
        $t_for_f:ty as $v_for_f:expr, $t_for_i:ty as $v_for_i:expr =>< $t_for_o:ty as $v_for_o:pat ,
        $($then:tt)*) => 
    {
        $crate::func_impl_func_for!($($then)*)
        $crate::func_impl_func_for!{$v_for_f, $v_for_i, $v_for_o}
    };
}