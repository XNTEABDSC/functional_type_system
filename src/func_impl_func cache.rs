
/*
HFoldRight:

<F,I,H,T,I1,IO>
(f,i,h,t,i1,io)
for {
    HFoldRight (F,(I,T)) > I1,
    F (I1,H) > IO
}
{
    where
}
(f,(i,HCons{head:h,tail:t})):(F,(I,HCons<H,T>)) > IO

*/
//( $($params:ident),+ )




macro_rules! func_impl_func_block_test {
    {
        < $($t_ps:ident),+ >
        $(where { $($where:tt)+ })?
        $impl_fn_name:ty $(as $impl_self:pat)?,
        $f_i:ty as $p_i:pat =>
        {
            $($for_tt:tt)*
            // $(
            //     $t_for_f:ty, $t_for_i:ty => $t_for_o:ty as
            //     $v_for_f:expr, $v_for_i:expr => $v_for_o:pat,
            // )*
        }
        $f_o:ty as $p_o:expr
    }=>{

        func_impl_func_block_test!{
            < $($t_ps),+ >
            $(where { $($where)+ })?
            $impl_fn_name $(as $impl_self)?,
            $f_i as $p_i =>
            pasted where{
                $crate::func_impl_func_where!(Func $($for_tt)*)
            }
            expr{
                $crate::func_impl_func_expr!($($for_tt)* );
            }
            $f_o as $p_o
        }
        // impl< $($t_ps),+ > $crate::func::Func<$f_i> for $impl_fn_name
        // where 
        //     // $( $t_for_f:$crate::func::Func<$t_for_i,Output = $t_for_o> ,)*
        //     $crate::func_impl_func_where!(where Func $($for_tt)* )
        //     $( $($where)+ )?
        // {
        //     fn call(self, $p_i : $f_i )->Self::Output{
        //         $(let $impl_self = self ;)?
        //         $crate::func_impl_func_expr!(expr $($for_tt)* );
        //         // $(let $v_for_o = $crate::func::call($v_for_i,$v_for_f)  ;)*
        //         return $p_o;
        //     }
        // }
    };

    {
        < $($t_ps:ident),+ >
        $(where { $($where:tt)+ })?
        $impl_fn_name:ty $(as $impl_self:pat)?,
        $f_i:ty as $p_i:pat =>
        pasted where{
            $($f_where:tt)*
        }
        expr{
            $($f_expr:tt)*
        }
        $f_o:ty as $p_o:expr
    }=>{

        impl< $($t_ps),+ > $crate::func::Func<$f_i> for $impl_fn_name
        where 
            // $( $t_for_f:$crate::func::Func<$t_for_i,Output = $t_for_o> ,)*
            $($f_where)*
            $( $($where)+ )?
        {
            fn call(self, $p_i : $f_i )->Self::Output{
                $(let $impl_self = self ;)?
                $($f_expr)*
                // $(let $v_for_o = $crate::func::call($v_for_i,$v_for_f)  ;)*
                return $p_o;
            }
        }
    };
}

struct ChainT<A,B>(pub A,pub B);
func_impl_func_block_test!{
    <A,B,I,O,M>
    ChainT<A,B> as ab,
    I as i=>{
        A,I=>M as 
        a,i=>m,
        B,M=>O as 
        b,m=>o
    }
    O as o
}
#[macro_export]
macro_rules! func_impl_func_where {
    (TFunc $t_for_f:ty, $t_for_i:ty, $t_for_o:ty) => {
        $t_for_f:$crate::func::TFunc<$t_for_i,Output = $t_for_o>
    };
    (Func $t_for_f:ty, $t_for_i:ty, $t_for_o:ty) => {
        $t_for_f:$crate::func::Func<$t_for_i,Output = $t_for_o>
    };
    (BiTFunc $t_for_f:ty, $t_for_i:ty, $t_for_o:ty) => {
        $t_for_f:$crate::func::TFunc<$t_for_i,Output = $t_for_o>+$crate::func::BiTFunc<$t_for_o,Input = $t_for_i>
    };
    (BiFunc $t_for_f:ty, $t_for_i:ty, $t_for_o:ty) => {
        $t_for_f:$crate::func::Func<$t_for_i,Output = $t_for_o>+$crate::func::BiFunc<$t_for_o,Input = $t_for_i>
    };
    ($prefix:ident)=>{};
    ($prefix:ident $t_for_f:ty, $t_for_i:ty => $t_for_o:ty, $($then:tt)*) => {
        $crate::func_impl_func_where!($prefix $t_for_f, $t_for_i, $t_for_o),
        $crate::func_impl_func_where!($prefix $($then)*)
    };
    ($prefix:ident 
        $t_for_f:ty, $t_for_i:ty => $t_for_o:ty as
        $v_for_f:expr, $v_for_i:expr => $v_for_o:pat,
        $($then:tt)*) => {
        $crate::func_impl_func_where!($prefix $t_for_f, $t_for_i, $t_for_o),
        $crate::func_impl_func_where!($prefix $($then)*)
    };
    ($prefix:ident 
        $t_for_f:ty as $v_for_f:expr, $t_for_i:ty as $v_for_i:expr => $t_for_o:ty as $v_for_o:pat ,
        $($then:tt)*) => {
        $crate::func_impl_func_where!($prefix $t_for_f, $t_for_i, $t_for_o),
        $crate::func_impl_func_where!($prefix $($then)*)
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
        $($then:tt)*) => {
        $crate::func_impl_func_for!{$v_for_f, $v_for_i, $v_for_o}
        $crate::func_impl_func_for!($($then)*)
    };
    ( 
        $t_for_f:ty as $v_for_f:expr, $t_for_i:ty as $v_for_i:expr => $t_for_o:ty as $v_for_o:pat ,
        $($then:tt)*) => {
        $crate::func_impl_func_for!{$v_for_f, $v_for_i, $v_for_o}
        $crate::func_impl_func_for!($($then)*)
    };
}
