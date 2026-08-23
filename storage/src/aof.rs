use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::sync::Mutex;

pub struct Aof {
    file: Mutex<File>,
    path: String,
}

impl Aof {
    pub fn new(path: &str) -> Self {
        let file = OpenOptions::new().create(true).append(true).read(true).open(path).unwrap();
        Self { file: Mutex::new(file), path: path.to_string() }
    }

    pub fn append(&self, cmd_name: &str, args: &[String]) {
        let mut payload = format!("*{}\r\n${}\r\n{}\r\n", args.len() + 1, cmd_name.len(), cmd_name);
        for arg in args {
            payload.push_str(&format!("${}\r\n{}\r\n", arg.len(), arg));
        }
        if let Ok(mut file) = self.file.lock() {
            let _ = file.write_all(payload.as_bytes()); // ذخیره دستور به فرمت استاندارد RESP
        }
    }

    pub fn read_all(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        if let Ok(mut file) = OpenOptions::new().read(true).open(&self.path) {
            let _ = file.read_to_end(&mut buf);
        }
        buf
    }
}