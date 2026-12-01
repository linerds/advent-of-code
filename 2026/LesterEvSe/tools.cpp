#include <iostream>

#include "tools.hpp"


void print_vec(const std::vector<int> &vec) {
    for (int elem : vec)
        std::cout << elem << ' ';
    std::cout << std::endl;
}

bool is_int(const std::string &str) {
    if (str.empty())
        return false;

    for (char ch : str)
        if (ch < '0' || ch > '9')
            return false;
    return true;
}