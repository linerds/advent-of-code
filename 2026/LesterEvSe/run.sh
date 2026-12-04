#!/bin/bash

set -e

g++ \
    main.cpp tools.cpp \
    first.cpp second.cpp third.cpp fourth.cpp \
    -o main

./main