
use std::env;
use std::ffi::CString;

use common::constants::MERKLE_SOME_FILE;

unsafe extern "C" {
    fn merkle_list_generate_with_output(
        list_payload: *const std::os::raw::c_char,
        output_file: *const std::os::raw::c_char,
    ) -> i32;
}

fn print_usage() {
    println!("用法:");
    println!("  cargo run --release --bin merkle_some_prepare -- --List '<json_list>' [output_file]");
    println!("示例:");
    println!("  cargo run --release --bin merkle_some_prepare -- --List '[\"alpha\",\"beta\"]'");
    println!("  cargo run --release --bin merkle_some_prepare -- --List 'alpha,beta,gamma'");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 || (args[1] != "--List" && args[1] != "List") {
        print_usage();
        std::process::exit(1);
    }

    let list_payload = args[2].as_str();
    let output_path = if args.len() >= 4 {
        args[3].as_str()
    } else {
        MERKLE_SOME_FILE
    };

    let payload_cstr = CString::new(list_payload).expect("invalid list payload");
    let output_cstr = CString::new(output_path).expect("invalid output path");
    let code = unsafe {
        merkle_list_generate_with_output(payload_cstr.as_ptr(), output_cstr.as_ptr())
    };

    if code == 0 {
        println!(
            "merkle staticlib call finished successfully: list={}, output={}",
            list_payload, output_path
        );
    } else if code == 2 {
        eprintln!("merkle staticlib call failed: invalid list/output encoding");
        std::process::exit(2);
    } else {
        eprintln!("merkle staticlib call failed, code={code}");
        std::process::exit(1);
    }
}
