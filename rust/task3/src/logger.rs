use std::sync::Mutex;

static LOG: Mutex<()> = Mutex::new(()); 

pub fn log_line(s: &str) {
    let _guard = LOG.lock().unwrap();
    println!("{}", s);
}

pub fn vec_to_str(v: &[i32]) -> String {
    let parts: Vec<String> = v.iter().map(|x| x.to_string()).collect();
    format!("[{}]", parts.join(" "))
}
