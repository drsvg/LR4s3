use crate::banker::Banker;
use crate::logger::{log_line, vec_to_str};
use crate::rng::Rng;
use std::thread;
use std::time::Duration;

pub fn run_process(bank: &Banker, p: usize, max_need: &[i32]) {
    let m = max_need.len();
    let name = format!("P{}", p);
    let mut rng = Rng::new(p);
    let mut need = max_need.to_vec(); // сколько ещё осталось запросить

    while need.iter().any(|&x| x > 0) {
        let mut req = vec![0i32; m];
        let mut any = false;
        for j in 0..m {
            // случайная часть оставшейся потребности
            if need[j] > 0 {
                req[j] = rng.int(0, need[j]);
                if req[j] > 0 {
                    any = true;
                }
            }
        }
        if !any {
            if let Some(j) = (0..m).find(|&j| need[j] > 0) {
                req[j] = 1;
            }
        }

        log_line(&format!("{} запрашивает {}", name, vec_to_str(&req)));
        bank.request(p, &req); // может заблокировать поток
        log_line(&format!("{} ПОЛУЧИЛ     {}", name, vec_to_str(&req)));
        for j in 0..m {
            need[j] -= req[j];
        }
        thread::sleep(Duration::from_millis(50));
    }

    log_line(&format!("{} работает с полным набором ресурсов...", name));
    thread::sleep(Duration::from_millis(100));
    bank.release_all(p);
    log_line(&format!("{} ЗАВЕРШИЛСЯ, ресурсы возвращены", name));
}
