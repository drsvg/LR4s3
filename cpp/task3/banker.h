#ifndef BANKER_H
#define BANKER_H

#include <condition_variable>
#include <mutex>
#include "types.h"
using namespace std;

class Banker {
    int n, m;                    // число процессов и типов ресурсов
    Vec avail;                   // свободные ресурсы
    Mat maxv, alloc;             // максимальные потребности и выдано сейчас
    mutex mtx;                   // защищает все поля выше
    condition_variable cv;       // "будильник" для ожидающих процессов

    bool isSafe(const Vec& av, const Mat& al, Vec* seq = nullptr) const;

public:
    Banker(Vec total, Mat maxNeed);

    // Проверка начального состояния
    bool initialSafety(Vec& seq);

    // Блокируется, пока выдача ресурсов процессу p не станет безопасной
    void request(int p, const Vec& req);

    // Процесс p возвращает все ресурсы и будит ожидающих
    void releaseAll(int p);
};

#endif