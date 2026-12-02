#include <chrono>
#include <ctime>
#include <iostream>
#include <thread>
#include "generator.h"
#include "search.h"
using namespace std;

using Clock = chrono::steady_clock;

int main(int argc, char** argv) {
    size_t n = argc > 1 ? stoull(argv[1]) : 2000000;
    unsigned T = argc > 2 ? atoi(argv[2]) : thread::hardware_concurrency();
    if (T == 0) T = 4;

    long today = static_cast<long>(time(nullptr)) / 86400;
    auto products = generateProducts(n, today);
    cout << "Размер массива: " << n << ", потоков: " << T << "\n";

    auto t0 = Clock::now();
    auto single = searchSingle(products, today);
    auto t1 = Clock::now();
    auto multi = searchMulti(products, today, T);
    auto t2 = Clock::now();

    double msSingle = chrono::duration<double, milli>(t1 - t0).count();
    double msMulti  = chrono::duration<double, milli>(t2 - t1).count();

    cout << "Время без многопоточности: " << msSingle << " мс\n";
    cout << "Время с многопоточностью:  " << msMulti << " мс\n";
    cout << "Ускорение: " << msSingle / msMulti << "x\n";
    cout << "Результаты совпадают: " << (single == multi ? "да" : "НЕТ") << "\n";
    cout << "Найдено продуктов с истекшим сроком: " << multi.size() << "\n\nПервые 10:\n";
    for (size_t k = 0; k < multi.size() && k < 10; ++k) {
        const auto& p = products[multi[k]];
        cout << "  " << p.name << " | " << p.maker << " | " << p.price << " руб. | изготовлен "
             << p.made.d << "." << p.made.m << "." << p.made.y << " | срок " << p.shelfDays << " дн.\n";
    }
}
