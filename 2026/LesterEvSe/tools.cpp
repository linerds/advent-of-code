#include <iostream>

#include "tools.hpp"


void print_vec(const std::vector<int> &vec) {
    for (int elem : vec)
        std::cout << elem << ' ';
    std::cout << std::endl;
}

void print_graph(const std::vector<std::unordered_set<int>> &edges) {
    for (int i = 0; i < edges.size(); ++i) {
        if (edges[i].size() == 0)
            continue;

        std::cout << i << ": {";
        for (auto elem : edges[i])
            std::cout << elem << ' ';

        std::cout << '}' << std::endl;
    }
}

bool in_vec(const std::vector<int> &vec, int target) {
    for (int elem : vec)
        if (elem == target)
            return true;
    return false;
}

bool is_int(const std::string &str) {
    if (str.empty())
        return false;

    for (char ch : str)
        if (ch < '0' || ch > '9')
            return false;
    return true;
}

int my_stoi(const std::string &str, int from, int len) {
    int res = 0;

    for (int i = from; i < from + len; ++i)
        res = res * 10 + str[i] - '0';

    return res;
}
