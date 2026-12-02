#ifndef PROCESS_H
#define PROCESS_H

#pragma once
#include "banker.h"
using namespace std;

void runProcess(Banker& bank, int p, const Vec& maxNeed);

#endif