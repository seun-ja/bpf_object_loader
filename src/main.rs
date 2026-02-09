fn main() {
    println!("{Provide file path}");

    let mut file_name = String::new();

    std::io::stdin().read_line(&mut file_name)?;

    bpf_object_loader::load_object(&file_name)?;
}
