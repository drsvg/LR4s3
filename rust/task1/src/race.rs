use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::sync::Barrier;
use std::thread;
use std::time::Instant;

use crate::primitives::Critical;
use crate::rng::Rng;

pub struct RaceResult {
    pub name: String,
    pub ms: f64,           // время гонки, мс
    pub order: Vec<usize>, // порядок финиша (order[0] - победитель)
    pub text: String,      // начало итоговой строки
    pub ok: bool,          // проверка целостности
}

struct SharedString(UnsafeCell<String>);
unsafe impl Sync for SharedString {}

pub fn race<L: Critical + Sync>(name: &str, n: usize, k: usize, lock: &L) -> RaceResult {
    let shared = SharedString(UnsafeCell::new(String::with_capacity(n * k)));
    let finish: Vec<AtomicUsize> = (0..n).map(|_| AtomicUsize::new(usize::MAX)).collect();
    let place = AtomicUsize::new(0);
    let ready = AtomicUsize::new(0);
    let go = AtomicBool::new(false);

    let start = thread::scope(|s| {
        for id in 0..n {
            let (shared, finish, place, ready, go) = (&shared, &finish, &place, &ready, &go);
            s.spawn(move || {
                let mut rng = Rng::new(id); 
                ready.fetch_add(1, Ordering::SeqCst);
                while !go.load(Ordering::SeqCst) {
                    thread::yield_now(); // ждём общий старт
                }
                for _ in 0..k {
                    let c = rng.ascii() as char;
                    lock.critical(|| unsafe {
                        (*shared.0.get()).push(c);
                    });
                }
                finish[place.fetch_add(1, Ordering::SeqCst)].store(id, Ordering::SeqCst);
            });
        }
        while ready.load(Ordering::SeqCst) < n {
            thread::yield_now();
        }
        let t0 = Instant::now();
        go.store(true, Ordering::SeqCst); // старт
        t0
    }); 
    let ms = start.elapsed().as_secs_f64() * 1000.0;

    let text = shared.0.into_inner();
    RaceResult {
        name: name.to_string(),
        ms,
        order: finish.iter().map(|a| a.load(Ordering::SeqCst)).collect(),
        ok: text.len() == n * k,
        text: text.chars().take(30).collect(),
    }
}

pub fn race_barrier(n: usize, k: usize) -> RaceResult {
    let slots: Vec<AtomicU8> = (0..n * k).map(|_| AtomicU8::new(b' ')).collect();
    let finish: Vec<AtomicUsize> = (0..n).map(|_| AtomicUsize::new(usize::MAX)).collect();
    let place = AtomicUsize::new(0);
    let barrier = Barrier::new(n);

    let start = Instant::now();
    thread::scope(|s| {
        for id in 0..n {
            let (slots, finish, place, barrier) = (&slots, &finish, &place, &barrier);
            s.spawn(move || {
                let mut rng = Rng::new(id);
                for step in 0..k {
                    slots[step * n + id].store(rng.ascii(), Ordering::Relaxed);
                    barrier.wait(); // ждём всех
                }
                finish[place.fetch_add(1, Ordering::SeqCst)].store(id, Ordering::SeqCst);
            });
        }
    });
    let ms = start.elapsed().as_secs_f64() * 1000.0;

    RaceResult {
        name: "Barrier".to_string(),
        ms,
        order: finish.iter().map(|a| a.load(Ordering::SeqCst)).collect(),
        ok: true,
        text: slots.iter().take(30).map(|a| a.load(Ordering::Relaxed) as char).collect(),
    }
}
