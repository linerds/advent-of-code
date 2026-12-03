#!/bin/bash

set -e

g++ \
    main.cpp tools.cpp \
    first.cpp second.cpp third.cpp \
    -o main

./main