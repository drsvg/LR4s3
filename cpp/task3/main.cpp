#include <thread>
#include <vector>
#include "banker.h"
#include "logger.h"
#include "process.h"
using namespace std;

int main() {
    Vec total = {10, 5, 7};                                                   // всего ресурсов A, B, C
    Mat maxNeed = {{7, 5, 3}, {3, 2, 2}, {9, 0, 2}, {2, 2, 2}, {4, 3, 3}};    // максимум для P0..P4
    int n = maxNeed.size();

    Banker bank(total, maxNeed);

    Vec seq;
    bool safe = bank.initialSafety(seq);
    string s = string("Начальное состояние безопасно: ") + (safe ? "да, последовательность: " : "НЕТ");
    for (int i : seq) s += "P" + to_string(i) + " ";
    logLine(s);

    vector<thread> ts;
    for (int p = 0; p < n; ++p)
        ts.emplace_back(runProcess, ref(bank), p, cref(maxNeed[p]));
    for (auto& t : ts) t.join();

    logLine("Все процессы завершены, взаимоблокировки не было.");
}