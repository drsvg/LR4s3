use crate::product::{expired, Product};
use std::thread;

/// Без многопоточности
pub fn search_single(products: &[Product], today: i64) -> Vec<usize> {
    let mut result = Vec::new();
    for (i, p) in products.iter().enumerate() {
        if expired(p, today) {
            result.push(i);
        }
    }
    result
}

/// С многопоточностью
pub fn search_multi(products: &[Product], today: i64, threads: usize) -> Vec<usize> {
    let n = products.len();
    let chunk = (n + threads - 1) / threads; 
    let mut parts: Vec<Vec<usize>> = vec![Vec::new(); threads];

    thread::scope(|s| {
        for (t, part) in parts.iter_mut().enumerate() {
            s.spawn(move || {
                let from = t * chunk;
                let to = (from + chunk).min(n);
                for i in from..to {
                    if expired(&products[i], today) {
                        part.push(i);
                    }
                }
            });
        }
    });

    parts.into_iter().flatten().collect()
}
