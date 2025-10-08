#![allow(non_snake_case)]
mod convert2utf16;
mod build_name_pipe;
fn main() {
    let h_pipe = match build_name_pipe::build(){
        Ok(t) => t,
        Err(e) => panic!("lỗi kết nối tới pipe: {e:?}"),
    };
    //let str = "abcdefgh";
    build_name_pipe::write_pipe2(h_pipe);
    println!("done write");
    build_name_pipe::read_pipe(h_pipe);
    println!("done read");
}
