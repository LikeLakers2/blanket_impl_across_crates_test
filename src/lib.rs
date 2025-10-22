use blanket_impl_here::DisplayRandomText;


pub struct SS;

impl DisplayRandomText for SS {
    fn do_that(&self) {
        println!("bye there");
    }
}
