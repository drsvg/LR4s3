#ifndef PRIMITIVES_H
#define PRIMITIVES_H

#include <atomic>
#include <chrono>
#include <condition_variable>
#include <mutex>
#include <thread>
using namespace std;

struct SpinLock {
    atomic_flag f = ATOMIC_FLAG_INIT;
    void lock()   { while (f.test_and_set(memory_order_acquire)) {} }
    void unlock() { f.clear(memory_order_release); }
};
struct SpinWaitLock {
    atomic<bool> locked{false};
    void lock() {
        int spins = 0;
        while (locked.exchange(true, memory_order_acquire)) {
            ++spins;
            if (spins < 20) {}
            else if (spins < 60) this_thread::yield();
            else this_thread::sleep_for(chrono::microseconds(1));
        }
    }
    void unlock() { locked.store(false, memory_order_release); }
};

class Monitor {
    mutex m;
    condition_variable cv;
    bool busy = false;
public:
    void enter() {
        unique_lock<mutex> l(m);
        cv.wait(l, [&] { return !busy; });
        busy = true;
    }
    void exit() {
        { lock_guard<mutex> l(m); busy = false; }
        cv.notify_one();
    }
};

#endif