mod generator;
mod product;
mod rng;
mod search;

use generator::generate_products;
use search::{search_multi, search_single};
use std::env;
use std::thread;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

fn main() {
    let args: Vec<String> = env::args().collect();
    let n: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(2_000_000);
    let default_threads = thread::available_parallelism().map(|x| x.get()).unwrap_or(4);
    let t: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(default_threads).max(1);

    let today = (SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() / 86400) as i64;
    let products = generate_products(n, today);
    println!("Размер массива: {}, потоков: {}", n, t);

    let t0 = Instant::now();
    let single = search_single(&products, today);
    let ms_single = t0.elapsed().as_secs_f64() * 1000.0;

    let t1 = Instant::now();
    let multi = search_multi(&products, today, t);
    let ms_multi = t1.elapsed().as_secs_f64() * 1000.0;

    println!("Время без многопоточности: {:.3} мс", ms_single);
    println!("Время с многопоточностью:  {:.3} мс", ms_multi);
    println!("Ускорение: {:.2}x", ms_single / ms_multi);
    println!("Результаты совпадают: {}", if single == multi { "да" } else { "НЕТ" });
    println!("Найдено продуктов с истекшим сроком: {}\n\nПервые 10:", multi.len());
    for &i in multi.iter().take(10) {
        let p = &products[i];
        println!(
            "  {} | {} | {:.2} руб. | изготовлен {}.{}.{} | срок {} дн.",
            p.name, p.maker, p.price, p.made.d, p.made.m, p.made.y, p.shelf_days
        );
    }
}
