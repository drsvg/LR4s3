#ifndef RACE_H
#define RACE_H

#include <atomic>
#include <random>
#include <chrono>
#include <string>
#include <thread>
#include <vector>
using namespace std;

using Clock = chrono::steady_clock;

struct RaceResult {
    string name;
    double ms = 0;        // время гонки, мс
    vector<int> order;    // порядок финиша потоков (order[0] - победитель)
    string text;          // начало итоговой строки
    bool ok = false;      // проверка целостности
};

template <class LockFn, class UnlockFn>
RaceResult race(const string& name, int N, int K, LockFn lockFn, UnlockFn unlockFn) {
    string shared;
    shared.reserve(static_cast<size_t>(N) * K);
    vector<int> finish(N, -1);
    atomic<int> place{0}, ready{0};
    atomic<bool> go{false};

    vector<thread> ts;
    for (int id = 0; id < N; ++id) {
        ts.emplace_back([&, id] {
            mt19937 rng(random_device{}() + id);           // свой генератор у каждого потока
            uniform_int_distribution<int> d(33, 126);
            ready++;
            while (!go) this_thread::yield();              // ождиание старта
            for (int k = 0; k < K; ++k) {
                char c = static_cast<char>(d(rng));
                lockFn();
                shared.push_back(c);                       // критическая секция
                unlockFn();
            }
            finish[place.fetch_add(1)] = id;               // финиш
        });
    }
    while (ready < N) this_thread::yield();
    auto t0 = Clock::now();
    go = true;
    for (auto& t : ts) t.join();
    auto t1 = Clock::now();

    RaceResult r;
    r.name = name;
    r.ms = chrono::duration<double, milli>(t1 - t0).count();
    r.order = finish;
    r.ok = shared.size() == static_cast<size_t>(N) * K;
    r.text = shared.substr(0, 30);
    return r;
}

RaceResult raceBarrier(int N, int K);

#endif