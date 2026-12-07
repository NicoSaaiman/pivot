fn main() {
    cc::Build::new()
        .cpp(true)
        .std("c++20")
        .file("src/cpp/ffi_lib.cpp")
        .file("src/cpp/creation.cpp")
        .file("src/cpp/deletion.cpp")
        .file("src/cpp/process.cpp")
        .file("src/cpp/resources.cpp")
        .file("src/cpp/utils.cpp")
        .compile("pivot_resource");
}
