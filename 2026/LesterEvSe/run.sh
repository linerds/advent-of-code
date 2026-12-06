#!/bin/bash

set -e

g++ \
    main.cpp tools.cpp \
    first.cpp second.cpp third.cpp fourth.cpp sixth.cpp \
    -o main

# clang++ -Wall -std=c++11 main.cpp tools.cpp \
#     first.cpp second.cpp third.cpp fourth.cpp sixth.cpp \
#     -o main

./main