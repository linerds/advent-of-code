#include <ios>
#include <iostream>
#include <fstream>
#include <cstdlib>
#include <unordered_map>
#include <map>
#include <vector>

#include "tools.hpp"

using namespace std;

int first() {
	ifstream iss("inputs/input");

	if (!iss) {
        std::cerr << "Unknown file" << std::endl;
        exit(1);
	}

    // Task
    unordered_map<int, int> umap;

    while (iss) {
        std::string input;
        iss >> input;

        if (is_int(input)) {
            umap[stoi(input)] += 1;
        }
    }
    

    // std::greater<int> for first part of the task (first start)
    map<int, vector<int>> map;
    
    for (auto it = umap.begin(); it != umap.end(); ++it)
        map[it->second].emplace_back(it->first);

    int count = 0;
    int res = 1;
    for (auto it = map.begin(); it != map.end(); ++it)
        for (int i = 0; i < it->second.size() && count < 3; ++i, ++count)
            res *= it->second[i];

    return res;
}