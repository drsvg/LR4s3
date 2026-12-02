use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex};
use std::thread;
use std::time::Duration;

pub trait Critical {
    fn critical<F: FnOnce()>(&self, f: F);
}
trait RawLock {
    fn lock(&self);
    fn unlock(&self);
}

struct Unlocker<'a, L: RawLock>(&'a L);

impl<'a, L: RawLock> Drop for Unlocker<'a, L> {
    fn drop(&mut self) {
        self.0.unlock();
    }
}

fn run_locked<L: RawLock, F: FnOnce()>(l: &L, f: F) {
    l.lock();
    let _guard = Unlocker(l);
    f();
}

macro_rules! critical_via_raw {
    ($t:ty) => {
        impl Critical for $t {
            fn critical<F: FnOnce()>(&self, f: F) {
                run_locked(self, f);
            }
        }
    };
}

pub struct MutexLock(Mutex<()>);

impl MutexLock {
    pub fn new() -> Self {
        MutexLock(Mutex::new(()))
    }
}

impl Critical for MutexLock {
    fn critical<F: FnOnce()>(&self, f: F) {
        let _guard = self.0.lock().unwrap();
        f();
    }
}

pub struct Semaphore {
    count: Mutex<usize>,
    cv: Condvar,
}

impl Semaphore {
    pub fn new(n: usize) -> Self {
        Semaphore { count: Mutex::new(n), cv: Condvar::new() }
    }
}

impl RawLock for Semaphore {
    fn lock(&self) {
        let mut c = self.count.lock().unwrap();
        while *c == 0 {
            c = self.cv.wait(c).unwrap();
        }
        *c -= 1;
    }
    fn unlock(&self) {
        {
            let mut c = self.count.lock().unwrap();
            *c += 1;
        }
        self.cv.notify_one();
    }
}
critical_via_raw!(Semaphore);

pub struct SpinLock {
    locked: AtomicBool,
}

impl SpinLock {
    pub fn new() -> Self {
        SpinLock { locked: AtomicBool::new(false) }
    }
}

impl RawLock for SpinLock {
    fn lock(&self) {
        while self.locked.swap(true, Ordering::Acquire) {
            std::hint::spin_loop();
        }
    }
    fn unlock(&self) {
        self.locked.store(false, Ordering::Release);
    }
}
critical_via_raw!(SpinLock);

pub struct SpinWaitLock {
    locked: AtomicBool,
}

impl SpinWaitLock {
    pub fn new() -> Self {
        SpinWaitLock { locked: AtomicBool::new(false) }
    }
}

impl RawLock for SpinWaitLock {
    fn lock(&self) {
        let mut spins = 0u32;
        while self.locked.swap(true, Ordering::Acquire) {
            spins += 1;
            if spins < 20 {
            } else if spins < 60 {
                thread::yield_now();
            } else {
                thread::sleep(Duration::from_micros(1));
            }
        }
    }
    fn unlock(&self) {
        self.locked.store(false, Ordering::Release);
    }
}
critical_via_raw!(SpinWaitLock);

pub struct Monitor {
    busy: Mutex<bool>,
    cv: Condvar,
}

impl Monitor {
    pub fn new() -> Self {
        Monitor { busy: Mutex::new(false), cv: Condvar::new() }
    }
}

impl RawLock for Monitor {
    fn lock(&self) {
        let mut busy = self.busy.lock().unwrap();
        while *busy {
            busy = self.cv.wait(busy).unwrap();
        }
        *busy = true;
    }
    fn unlock(&self) {
        {
            let mut busy = self.busy.lock().unwrap();
            *busy = false;
        }
        self.cv.notify_one();
    }
}
critical_via_raw!(Monitor);
