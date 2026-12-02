#ifndef PRODUCT_H
#define PRODUCT_H

#include <string>
using namespace std;

struct Date { int d, m, y; };

struct Product {
    string name;
    double price;
    string maker;
    Date made;        // дата изготовления
    int shelfDays;    // срок годности в днях
};

inline long daysFromCivil(Date dt) {
    int y = dt.y - (dt.m <= 2);
    long era = (y >= 0 ? y : y - 399) / 400;
    unsigned yoe = static_cast<unsigned>(y - era * 400);
    unsigned doy = (153 * (dt.m + (dt.m > 2 ? -3 : 9)) + 2) / 5 + dt.d - 1;
    unsigned doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    return era * 146097 + static_cast<long>(doe) - 719468;
}

inline bool expired(const Product& p, long today) {
    return daysFromCivil(p.made) + p.shelfDays < today;
}

#endif