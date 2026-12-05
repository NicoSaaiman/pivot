fn main() {
    cc::Build::new()
        .cpp(true)
        .std("c++20")
        .file("src/cpp/ffi_lib.cpp")
        .compile("pivot_resource");
}
