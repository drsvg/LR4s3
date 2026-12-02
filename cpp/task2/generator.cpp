// generator.cpp
#include "generator.h"
#include <random>
using namespace std;

vector<Product> generateProducts(size_t n, long today) {
    static const char* names[]  = {"Молоко", "Кефир", "Хлеб", "Сыр", "Йогурт", "Колбаса", "Печенье", "Сок"};
    static const char* makers[] = {"Вимм-Билль-Данн", "Простоквашино", "Дымов", "Хлебозавод №1", "Данон"};
    mt19937 rng(12345);   // фиксированный seed
    uniform_int_distribution<int> iName(0, 7), iMaker(0, 4), dDay(1, 28), dMon(1, 12),
        dYear(2024, 2026), dShelf(1, 730);
    uniform_real_distribution<double> dPrice(20.0, 1000.0);

    vector<Product> v;
    v.reserve(n);
    for (size_t i = 0; i < n; ++i) {
        Date dt{dDay(rng), dMon(rng), dYear(rng)};
        if (daysFromCivil(dt) > today) dt.y = 2025;   // изготовлено не в будущем
        v.push_back({names[iName(rng)], dPrice(rng), makers[iMaker(rng)], dt, dShelf(rng)});
    }
    return v;
}
