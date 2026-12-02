#include "primitives.h"
#include "race.h"
#include <iostream>
#include <string>
#include <vector>
#include <iomanip>
#include <mutex>
#include <semaphore>
using namespace std;

int main(int argc, char** argv) {
    int N = argc > 1 ? atoi(argv[1]) : 8;
    int K = argc > 2 ? atoi(argv[2]) : 20000;
    int R = argc > 3 ? atoi(argv[3]) : 5;
    cout << "Потоков: " << N << ", символов на поток: " << K << ", повторов: " << R << "\n\n";

    const vector<string> names = {"Mutex", "Semaphore", "Barrier", "SpinLock", "SpinWait", "Monitor"};
    vector<double> total(names.size(), 0);
    vector<RaceResult> last(names.size());

    for (int rep = 0; rep < R; ++rep) {
        mutex mtx;
        binary_semaphore sem(1);
        SpinLock sl;
        SpinWaitLock sw;
        Monitor mon;

        vector<RaceResult> res;
        res.push_back(race("Mutex",     N, K, [&] { mtx.lock(); },   [&] { mtx.unlock(); }));
        res.push_back(race("Semaphore", N, K, [&] { sem.acquire(); }, [&] { sem.release(); }));
        res.push_back(raceBarrier(N, K));
        res.push_back(race("SpinLock",  N, K, [&] { sl.lock(); },    [&] { sl.unlock(); }));
        res.push_back(race("SpinWait",  N, K, [&] { sw.lock(); },    [&] { sw.unlock(); }));
        res.push_back(race("Monitor",   N, K, [&] { mon.enter(); },  [&] { mon.exit(); }));

        for (size_t i = 0; i < res.size(); ++i) { total[i] += res[i].ms; last[i] = res[i]; }
    }

    cout << left << setw(12) << "Примитив" << setw(14) << "Среднее, мс"
         << setw(10) << "Целость" << setw(22) << "Победитель (поток)" << "Начало строки\n";
    cout << string(80, '-') << "\n";
    for (size_t i = 0; i < names.size(); ++i) {
        cout << left << setw(12) << names[i]
             << setw(14) << fixed << setprecision(2) << total[i] / R
             << setw(10) << (last[i].ok ? "OK" : "ОШИБКА")
             << setw(22) << last[i].order[0]
             << last[i].text << "\n";
    }
    cout << "\nПорядок финиша в последнем запуске (Mutex): ";
    for (int id : last[0].order) cout << id << ' ';
    cout << "\n";
}