#include <ios>
#include <iostream>
#include <fstream>
#include <cstdlib> // for exit func
#include <unordered_map>
#include <map>
#include <vector>

#include "tools.hpp"

int first_day() {
	std::ifstream inf("input", std::ios_base::in);

	if (!inf) {
        std::cerr << "Unknown file" << std::endl;
        exit(1);
	}

    // Task
    std::unordered_map<int, int> umap;

    while (inf) {
        std::string input;
        inf >> input;

        if (is_int(input)) {
            umap[std::stoi(input)] += 1;
        }
    }
    

    // std::greater<int> for first part of the task (first start)
    std::map<int, std::vector<int>> map;
    
    for (auto it = umap.begin(); it != umap.end(); ++it)
        map[it->second].emplace_back(it->first);

    int count = 0;
    int res = 1;
    for (auto it = map.begin(); it != map.end(); ++it)
        for (int i = 0; i < it->second.size() && count < 3; ++i, ++count)
            res *= it->second[i];

    return res;
}