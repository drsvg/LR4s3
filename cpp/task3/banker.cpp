#include "banker.h"
using namespace std;

Banker::Banker(Vec total, Mat maxNeed)
    : n(maxNeed.size()), m(total.size()), avail(total), maxv(maxNeed), alloc(n, Vec(m, 0)) {}

bool Banker::isSafe(const Vec& av, const Mat& al, Vec* seq) const {
    Vec work = av;                      
    vector<bool> fin(n, false);     
    int cnt = 0;
    bool progress = true;
    while (progress) {
        progress = false;
        for (int i = 0; i < n; ++i) {
            if (fin[i]) continue;
            bool ok = true;
            for (int j = 0; j < m; ++j)
                if (maxv[i][j] - al[i][j] > work[j]) { ok = false; break; }
            if (ok) {
                for (int j = 0; j < m; ++j) work[j] += al[i][j];            
                fin[i] = true; ++cnt; progress = true;
                if (seq) seq->push_back(i);
            }
        }
    }
    return cnt == n;
}

bool Banker::initialSafety(Vec& seq) {
    lock_guard<mutex> l(mtx);
    return isSafe(avail, alloc, &seq);
}

void Banker::request(int p, const Vec& req) {
    unique_lock<mutex> l(mtx);
    cv.wait(l, [&] {
        for (int j = 0; j < m; ++j)
            if (req[j] > avail[j]) return false;                 // ресурсов сейчас нет
        Vec av = avail; Mat al = alloc;                          // пробная выдача
        for (int j = 0; j < m; ++j) { av[j] -= req[j]; al[p][j] += req[j]; }
        return isSafe(av, al);                                   
    });
    for (int j = 0; j < m; ++j) { avail[j] -= req[j]; alloc[p][j] += req[j]; }   // выдача 
}

void Banker::releaseAll(int p) {
    {
        lock_guard<mutex> l(mtx);
        for (int j = 0; j < m; ++j) { avail[j] += alloc[p][j]; alloc[p][j] = 0; }
    }
    cv.notify_all();   
}
