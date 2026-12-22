use crate::fs::{FileSystem, NodeTypes};

mod fs;


fn main() {
    println!("Hello, world!");

    let mut fs = FileSystem::new();

    fs.create(
        NodeTypes::File,
        "/dev",
        "my-file.txt"
    );


    fs.create(
        NodeTypes::File,
        "/usr/myuser/newproject/ds/",
        "new-file.txt"
    );

    fs.create(
        NodeTypes::File,
        "/dev",
        "foofile.py"
    );



    






}
