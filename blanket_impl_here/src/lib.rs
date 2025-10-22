
pub trait DisplayRandomText {
    fn do_that(&self);
}

impl<T: ToString> DisplayRandomText for T {
    fn do_that(&self) {
        println!("hi there")
    }
}