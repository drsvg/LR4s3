#ifndef SEARCH_H
#define SEARCH_H

#include <vector>
#include "product.h"
using namespace std;

vector<size_t> searchSingle(const vector<Product>& products, long today);
vector<size_t> searchMulti(const vector<Product>& products, long today, unsigned threads);

#endif