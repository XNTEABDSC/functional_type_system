pub mod func;
pub mod test_curry;
pub mod hlist;
pub mod functor;
pub mod tuple;
pub mod utils;
pub mod chain;
pub mod funcs;
pub mod adv_impl_func;

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
