#include "search.h"
#include <algorithm>
#include <thread>
using namespace std;

// Без многопоточности
vector<size_t> searchSingle(const vector<Product>& products, long today) {
    vector<size_t> result;
    for (size_t i = 0; i < products.size(); ++i)
        if (expired(products[i], today)) result.push_back(i);
    return result;
}

// С многопоточностью
vector<size_t> searchMulti(const vector<Product>& products, long today, unsigned threads) {
    size_t n = products.size();
    vector<vector<size_t>> parts(threads);
    vector<thread> ts;
    size_t chunk = (n + threads - 1) / threads;  

    for (unsigned t = 0; t < threads; ++t) {
        ts.emplace_back([&, t] {
            size_t from = t * chunk, to = min(n, from + chunk);
            for (size_t i = from; i < to; ++i)
                if (expired(products[i], today)) parts[t].push_back(i);
        });
    }
    for (auto& th : ts) th.join();

    vector<size_t> result;                        // склейка в порядке потоков
    for (auto& p : parts) result.insert(result.end(), p.begin(), p.end());
    return result;
}
