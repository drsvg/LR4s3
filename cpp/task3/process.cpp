#include "process.h"
#include <chrono>
#include <random>
#include <thread>
#include "logger.h"
using namespace std;

void runProcess(Banker& bank, int p, const Vec& maxNeed) {
    int m = maxNeed.size();
    string name = "P" + to_string(p);
    mt19937 rng(random_device{}() + p);
    Vec need = maxNeed;   // сколько ещё осталось запросить

    auto remaining = [&] { for (int x : need) if (x) return true; return false; };

    while (remaining()) {
        Vec req(m, 0);
        bool any = false;
        for (int j = 0; j < m; ++j) {   // случайная часть оставшейся потребности
            if (need[j] > 0) {
                req[j] = uniform_int_distribution<int>(0, need[j])(rng);
                any |= req[j] > 0;
            }
        }
        if (!any)  
            for (int j = 0; j < m; ++j) if (need[j] > 0) { req[j] = 1; break; }

        logLine(name + " запрашивает " + vecToStr(req));
        bank.request(p, req);         
        logLine(name + " ПОЛУЧИЛ     " + vecToStr(req));
        for (int j = 0; j < m; ++j) need[j] -= req[j];
        this_thread::sleep_for(chrono::milliseconds(50));
    }

    logLine(name + " работает с полным набором ресурсов...");
    this_thread::sleep_for(chrono::milliseconds(100));
    bank.releaseAll(p);
    logLine(name + " ЗАВЕРШИЛСЯ, ресурсы возвращены");
}
