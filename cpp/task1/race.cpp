#include "race.h"
#include <barrier>
#include <random>
using namespace std;

RaceResult raceBarrier(int N, int K) {
    string shared(static_cast<size_t>(N) * K, ' ');
    vector<int> finish(N, -1);
    atomic<int> place{0};
    barrier bar(N);

    vector<thread> ts;
    auto t0 = Clock::now();
    for (int id = 0; id < N; ++id) {
        ts.emplace_back([&, id] {
            mt19937 rng(random_device{}() + id);
            uniform_int_distribution<int> d(33, 126);
            for (int k = 0; k < K; ++k) {
                shared[static_cast<size_t>(k) * N + id] = static_cast<char>(d(rng));
                bar.arrive_and_wait();                      // ождиание всех
            }
            finish[place.fetch_add(1)] = id;
        });
    }
    for (auto& t : ts) t.join();
    auto t1 = Clock::now();

    RaceResult r;
    r.name = "Barrier";
    r.ms = chrono::duration<double, milli>(t1 - t0).count();
    r.order = finish;
    r.ok = true;
    r.text = shared.substr(0, 30);
    return r;
}
