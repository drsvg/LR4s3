mod primitives;
mod race;
mod rng;

use primitives::{Monitor, MutexLock, Semaphore, SpinLock, SpinWaitLock};
use race::{race, race_barrier};
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    let n: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(8);
    let k: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(20000);
    let r: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(5);
    println!("Потоков: {}, символов на поток: {}, повторов: {}\n", n, k, r);

    let names = ["Mutex", "Semaphore", "Barrier", "SpinLock", "SpinWait", "Monitor"];
    let mut total = vec![0.0f64; names.len()];
    let mut last = Vec::new();

    for _ in 0..r {
        let mtx = MutexLock::new();
        let sem = Semaphore::new(1);
        let sl = SpinLock::new();
        let sw = SpinWaitLock::new();
        let mon = Monitor::new();

        let res = vec![
            race("Mutex", n, k, &mtx),
            race("Semaphore", n, k, &sem),
            race_barrier(n, k),
            race("SpinLock", n, k, &sl),
            race("SpinWait", n, k, &sw),
            race("Monitor", n, k, &mon),
        ];
        for (i, x) in res.iter().enumerate() {
            total[i] += x.ms;
        }
        last = res;
    }

    println!("{:<12}{:<14}{:<10}{:<22}{}", "Примитив", "Среднее, мс", "Целость", "Победитель (поток)", "Начало строки");
    println!("{}", "-".repeat(80));
    for (i, x) in last.iter().enumerate() {
        println!(
            "{:<12}{:<14.2}{:<10}{:<22}{}",
            names[i],
            total[i] / r as f64,
            if x.ok { "OK" } else { "ОШИБКА" },
            x.order[0],
            x.text
        );
    }
    print!("\nПорядок финиша в последнем запуске (Mutex): ");
    for id in &last[0].order {
        print!("{} ", id);
    }
    println!();
}
