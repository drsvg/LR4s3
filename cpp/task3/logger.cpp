#include "logger.h"
#include <iostream>
#include <mutex>
using namespace std;

static mutex logMtx;   

void logLine(const string& s) {
    lock_guard<mutex> l(logMtx);
    cout << s << endl;
}

string vecToStr(const Vec& v) {
    string s = "[";
    for (size_t i = 0; i < v.size(); ++i) s += (i ? " " : "") + to_string(v[i]);
    return s + "]";
}
