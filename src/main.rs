use std::os::raw::c_int;

#[link(name = "example")]
unsafe extern "C" {
    fn add(a: c_int, b: c_int) -> c_int;
}

fn add_safely(a: c_int, b: c_int) -> c_int {
    unsafe { add(a, b) }
}

fn main() {
    add_safely(5, 3);
}

/*
1） gcc -shared -o libexample.so -fPIC example.c
2） 把共享库复制到target/debug 或 target/release，执行 RUSTFLAGS="-L." cargo run
*/
