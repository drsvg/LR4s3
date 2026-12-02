use crate::types::{Mat, ResVec};
use std::sync::{Condvar, Mutex};

struct State {
    avail: ResVec, // свободные ресурсы
    alloc: Mat,    // выдано сейчас
}

pub struct Banker {
    n: usize,        // число процессов
    m: usize,        // число типов ресурсов
    maxv: Mat,       // максимальные потребности
    state: Mutex<State>,
    cv: Condvar,     // "будильник" для ожидающих процессов
}

impl Banker {
    pub fn new(total: ResVec, max_need: Mat) -> Self {
        let n = max_need.len();
        let m = total.len();
        Banker {
            n,
            m,
            maxv: max_need,
            state: Mutex::new(State { avail: total, alloc: vec![vec![0; m]; n] }),
            cv: Condvar::new(),
        }
    }

    fn safe_sequence(&self, avail: &[i32], alloc: &[ResVec]) -> Option<Vec<usize>> {
        let mut work = avail.to_vec();
        let mut fin = vec![false; self.n]; 
        let mut seq = Vec::new();
        let mut progress = true;
        while progress {
            progress = false;
            for i in 0..self.n {
                if fin[i] {
                    continue;
                }
                let ok = (0..self.m).all(|j| self.maxv[i][j] - alloc[i][j] <= work[j]);
                if ok {
                    for j in 0..self.m {
                        work[j] += alloc[i][j]; // процесс вернул ресурсы
                    }
                    fin[i] = true;
                    progress = true;
                    seq.push(i);
                }
            }
        }
        if seq.len() == self.n { Some(seq) } else { None }
    }

    /// Проверка начального состояния
    pub fn initial_safety(&self) -> Option<Vec<usize>> {
        let st = self.state.lock().unwrap();
        self.safe_sequence(&st.avail, &st.alloc)
    }

    // Можно ли выдать req процессу p
    fn can_grant(&self, st: &State, p: usize, req: &[i32]) -> bool {
        if (0..self.m).any(|j| req[j] > st.avail[j]) {
            return false; // ресурсов сейчас нет
        }
        let mut av = st.avail.clone(); // пробная выдача на копиях
        let mut al = st.alloc.clone();
        for j in 0..self.m {
            av[j] -= req[j];
            al[p][j] += req[j];
        }
        self.safe_sequence(&av, &al).is_some()
    }

    pub fn request(&self, p: usize, req: &[i32]) {
        let guard = self.state.lock().unwrap();
        let mut st = self
            .cv
            .wait_while(guard, |s| !self.can_grant(s, p, req))
            .unwrap();
        // выдача по-настоящему
        let State { avail, alloc } = &mut *st;
        for j in 0..self.m {
            avail[j] -= req[j];
            alloc[p][j] += req[j];
        }
    }

    /// Процесс p возвращает все ресурсы и будит ожидающих
    pub fn release_all(&self, p: usize) {
        {
            let mut st = self.state.lock().unwrap();
            let State { avail, alloc } = &mut *st;
            for j in 0..self.m {
                avail[j] += alloc[p][j];
                alloc[p][j] = 0;
            }
        } 
        self.cv.notify_all(); 
    }
}
