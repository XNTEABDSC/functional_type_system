pub fn type_hint_fn_once_2<A,B,C,F>(f:F)->F
where F:FnOnce(A,B)->C
{
    f
}