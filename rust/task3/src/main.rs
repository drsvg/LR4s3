mod banker;
mod logger;
mod process;
mod rng;
mod types;

use banker::Banker;
use logger::log_line;
use process::run_process;
use std::thread;
use types::Mat;

fn main() {
    let total = vec![10, 5, 7]; 
    let max_need: Mat = vec![
        vec![7, 5, 3], // P0
        vec![3, 2, 2], // P1
        vec![9, 0, 2], // P2
        vec![2, 2, 2], // P3
        vec![4, 3, 3], // P4
    ];
    let n = max_need.len();

    let bank = Banker::new(total, max_need.clone());

    let mut s = String::from("Начальное состояние безопасно: ");
    match bank.initial_safety() {
        Some(seq) => {
            s += "да, последовательность: ";
            for i in seq {
                s += &format!("P{} ", i);
            }
            log_line(&s);
        }
        None => {
            s += "НЕТ";
            log_line(&s);
            return;
        }
    }

    thread::scope(|sc| {
        for p in 0..n {
            let bank = &bank;
            let need = &max_need[p];
            sc.spawn(move || run_process(bank, p, need));
        }
    });

    log_line("Все процессы завершены, взаимоблокировки не было.");
}
