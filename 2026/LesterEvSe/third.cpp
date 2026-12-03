#include <ios>
#include <iostream>
#include <fstream>
#include <cstdlib>
#include <map>
#include <set>

using namespace std;

int find_square(
    map<int, set<int>> &table,
    map<int, set<int>>::iterator start_it,
    set<int>::iterator start_inner_it
) {
    int res = 0;
    int x = start_it->first;
    int y = *(start_inner_it++);

    for (auto it = start_inner_it; it != start_it->second.end(); ++it) {
        int len = (*it) - y;
        
        res += table.find(x+len) != table.end() &&
            table[x+len].find(y) != table[x+len].end() &&
            table[x+len].find(*it) != table[x+len].end();
    }

    return res;
}

bool is_square(map<int, set<int>> &table, int r, int c, int nr, int nc) {
    int rdiff = nr - r;
    int cdiff = nc - c;

    //  01
    //      14
    //
    // 30 
    //     43
    // 
    // rd = 1, cd = 3

    int r3 = nr + cdiff;
    int c3 = nc - rdiff;

    int r4 = r + cdiff;
    int c4 = c - rdiff;

    return
        table.find(r3) != table.end() &&
        table[r3].find(c3) != table[r3].end() &&

        table.find(r4) != table.end() &&
        table[r4].find(c4) != table[r4].end();
}

int find_square_2(
    map<int, set<int>> &table,
    map<int, set<int>>::iterator start_it,
    set<int>::iterator start_inner_it
) {
    int res = 0;
    bool first_it = true;

    int r = start_it->first;
    int c = *(start_inner_it++);

    for (auto it = start_it; it != table.end(); ++it) {
        const auto &set = it->second;

        std::set<int>::iterator inner_it;
        if (first_it) {
            inner_it = start_inner_it;
            first_it = false;
        } else {
            inner_it = set.begin();
        }

        while (inner_it != set.end()) {
            int nc = *inner_it;

            // Just too lazy to make it with lower_bound
            if (nc <= c) {
                ++inner_it;
                continue;
            }
            
            res += is_square(table, r, c, it->first, nc);

            ++inner_it;
        }
    }
    return res;
}

int third(bool first) {
	ifstream iss("inputs/input3");

	if (!iss) {
        cerr << "Unknown file" << endl;
        exit(1);
	}

    map<int, set<int>> table;

    int i = 0;
    while (iss) {
        string input;
        iss >> input;

        for (int j = 0; j < input.size(); ++j)
            if (input[j] == '#')
                table[i].emplace(j);
        ++i;
    }

    int res = 0;
    for (auto it = table.begin(); it != table.end(); ++it) {
        const auto &set = it->second;

        for (auto inner_it = set.begin(); inner_it != set.end(); ++inner_it) {
            if (first)
                res += find_square(table, it, inner_it);
            else
                res += find_square_2(table, it, inner_it);
        }
    }
    
    return res;
}