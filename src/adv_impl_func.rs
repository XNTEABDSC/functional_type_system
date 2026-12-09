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

#[macro_export]        
macro_rules! func_impl_func{
    // (
    //     < $($t_ps:ident),+ >
    //     $(where { $($where:tt)+ })?
    //     $impl_fn_name:ty :
    //     ($f_i:ty : $p_i:pat)> 
    //     for {
    //         $( 
    //             $t_for_f:ty, $t_for_i:ty => $t_for_o:ty;
    //             $v_for_f:expr, v_for_i:expr => $v_for_o:pat_param
    //             // ($t_for_f:ty : $v_for_f:expr) 
    //             // :
    //             // ($t_for_i:ty : $v_for_i:expr)
    //             // >
    //             // ($t_for_o:ty : $v_for_o:pat_param)
    //         ),*
    //     }
    //     ($f_o:ty : $p_o:expr)
    // )=>{
    //     impl< $($t_ps),+ > $crate::func::TFunc<$f_i> for $impl_fn_name
    //     where 
    //         $( $t_for_f:$crate::func::TFunc<$t_for_i,Output = $t_for_o> ,)*
    //         $( $($where)+ )?
    //     {
    //         type Output = $f_o;
    //     }

    //     impl< $($t_ps),+ > $crate::func::Func<$f_i> for $impl_fn_name
    //     where 
    //         $( $t_for_f:$crate::func::Func<$t_for_i,Output = $t_for_o> ,)*
    //         $( $($where)+ )?
    //     {
    //         fn call(self, $p_i : $f_i )->Self::Output{
    //             $(let $v_for_o = $crate::func::call($v_for_i,$v_for_f)  ;)*
    //             return $p_o;
    //         }
    //     }
    // };


    (
        < $($t_ps:ident),+ >
        $(where { $($where:tt)+ })?
        $impl_fn_name:ty :
        ($f_i:ty : $p_i:pat)> 
        for {
            $( 
                ($t_for_f:ty : $v_for_f:expr) 
                :
                ($t_for_i:ty : $v_for_i:expr)
                >
                ($t_for_o:ty : $v_for_o:pat_param)
            ),*
        }
        ($f_o:ty : $p_o:expr)
    )=>{
        impl< $($t_ps),+ > $crate::func::TFunc<$f_i> for $impl_fn_name
        where 
            $( $t_for_f:$crate::func::TFunc<$t_for_i,Output = $t_for_o> ,)*
            $( $($where)+ )?
        {
            type Output = $f_o;
        }

        impl< $($t_ps),+ > $crate::func::Func<$f_i> for $impl_fn_name
        where 
            $( $t_for_f:$crate::func::Func<$t_for_i,Output = $t_for_o> ,)*
            $( $($where)+ )?
        {
            fn call(self, $p_i : $f_i )->Self::Output{
                $(let $v_for_o = $crate::func::call($v_for_i,$v_for_f)  ;)*
                return $p_o;
            }
        }
    };

    (
        < $($t_ps:ident),+ >
        $(where { $($where:tt)+ })?
        $impl_fn_name:ty :
        $f_i:ty> 
        for {
            $( $for_f:ty : $for_i:ty > $for_o:ty ),*
        }
        $f_o:ty
        
    )=>{
        impl< $($t_ps),+ > $crate::func::TFunc<$f_i> for $impl_fn_name
        where 
            $( $for_f:$crate::func::TFunc<$for_i,Output = $for_o> ,)*
            $( $($where:tt)+ )?
        {
            type Output = $f_o;
        }
    };
}


#[cfg(test)]
mod tests{
use frunk::{HCons, HNil};

use crate::struct_unit;

use super::*;

struct_unit!(HFoldLeft2);

// adv_impl_func!(
//     HFoldLeft2:
//     <F,I>
//     for{

//     }
//     (F,(I,HNil))>HNil
// );
func_impl_func!(
    <F,I>
    HFoldLeft2:
    (
        (F,(I,HNil)):
        (_,(i,_))
    )>
    for{

    }
    (I:i)
);
// adv_impl_func!(
//     HFoldLeft2:
//     <F,I,H,T,I1,IO>
//     for{
//         F: (I,H)>I1,
//         HFoldLeft2: (F,(I1,T))>IO
//     }
//     (F,(I,HCons<H,T>))>IO
// );
func_impl_func!(
    <F,I,H,T,I1,IO>
    where {
        F:Clone
    }
    HFoldLeft2:
    (
        (F,(I,HCons<H,T>)):
        (f,(i,HCons{head:h,tail:t}))
    )>
    for {
        (F:f.clone()) : ((I,H):(i,h)) > (I1:i1),
        (HFoldLeft2:HFoldLeft2) : ( (F,(I1,T)):(f,(i1,t)) ) > (IO:io)
    }
    (IO:io)
);

}