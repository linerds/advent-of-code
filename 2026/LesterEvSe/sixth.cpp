#include <cassert>
#include <cmath>
#include <functional>
#include <ios>
#include <iostream>
#include <fstream>
#include <cstdlib>
#include <string>
#include <unordered_set>
#include <unordered_map>
#include <vector>
#include <queue>

#include "tools.hpp"

using namespace std;

vector<int> get_nums(const string &input) {
    vector<int> nums;    
    int prev = 0;

    for (int i = 0; i < input.size(); ++i) {
        if (input[i] != '-' && input[i] != ',')
            continue;

        nums.emplace_back(my_stoi(input, prev, i-prev));
        prev = i+1;
    }
    nums.emplace_back(my_stoi(input, prev, input.size()-prev));

    return nums;
}

void emplace_if(unordered_map<int, vector<int>> &edges, int from, int to) {
    if (!in_vec(edges[from], to))
        edges[from].emplace_back(to);
}

int calc_first(const unordered_map<int, vector<int>> &edges) {
    unordered_set<int> memo;

    queue<int> q;
    for (const auto &pair : edges)
        if (pair.second.size() == 3) {
            q.emplace(pair.first);
            memo.emplace(pair.first);
        }
    
    int last = -1;
    while (!q.empty()) {
        int curr = q.front();
        q.pop();
        last = curr;

        for (int elem : edges.at(curr)) {
            if (memo.find(elem) != memo.end())
                continue;

            q.emplace(elem);
            memo.emplace(elem);
        }
    }

    return last;
}

int calc_layer(const unordered_map<int, vector<int>> &edges, int target) {
    unordered_set<int> memo;
    queue<pair<int, int>> q;

    for (const auto &pair : edges) {
        if (pair.first == target && (pair.second.size() == 2 || pair.second.size() == 3))
            return 0;

        if (pair.second.size() == 3) {
            q.emplace(make_pair(pair.first, 0));
            memo.emplace(pair.first);
        }
    }
    
    while (!q.empty()) {
        int curr = q.front().first;
        int layer = ++q.front().second;
        q.pop();

        for (int elem : edges.at(curr)) {
            if (elem == target)
                return layer;

            if (memo.find(elem) != memo.end())
                continue;

            q.emplace(make_pair(elem, layer));
            memo.emplace(elem);
        }
    }

    return -1;
}

int calc_dist(const unordered_map<int, vector<int>> &edges, int from, int to) {
    if (from == to)
        return 0;

    unordered_set<int> memo;
    queue<pair<int, int>> q;
    q.emplace(make_pair(from, 0));
    memo.emplace(from);

    while (!q.empty()) {
        int curr = q.front().first;
        int dist = ++q.front().second;
        q.pop();

        for (int elem : edges.at(curr)) {
            if (to == elem)
                return dist;
            if (memo.find(elem) != memo.end())
                continue;

            q.emplace(make_pair(elem, dist));
            memo.emplace(elem);
        }
    }

    return -1;
}

void find_coord_diff(const unordered_map<int, vector<int>> &edges, int edge1, int edge2) {
    vector<int> line = {edge1};
    queue<int> q_prep;

    if (calc_dist(edges, edges.at(edge1)[0], edge2) == 39)
        line.emplace_back(edges.at(edge1)[0]);
    else
        line.emplace_back(edges.at(edge1)[1]);

    //cout << line.size() << endl;
//
    //cout << edges.at(898).size() << ' ' << edges.at(298).size() << endl;
    //exit(0);

    // int i = 0;
    while (line.back() != edge2) {
        // print_vec(line);

        //cout << line.back() << endl;
        // cout << "elems: ";
        for (int elem : edges.at(line.back())) {
            // cout << elem << ' ';
            if (elem != line[line.size()-2] && (edges.at(elem).size() == 3 || edges.at(elem).size() == 2)) {
                line.emplace_back(elem);
                break;
            }
        }
        // cout << endl;
        
        // if (++i >= 50)
        //     exit(0);
    }
    
    // cout << "here" << ' ';
    // exit(0);
    queue<pair<int, int>> q;
    unordered_set<int> memo;
    for (int elem : line) {
        q.emplace(make_pair(elem, 0));
        memo.emplace(elem);
    }

    while (!q.empty()) {
        int curr = q.front().first;
        int dist = ++q.front().second;
        //cout << curr << ' ' << dist << endl;
        q.pop();

        for (int elem : edges.at(curr)) {
            if (memo.find(elem) != memo.end())
                continue;
            if (elem == 1 || elem == 2 || elem == 3 || elem == 2026)
                cout << "elem: " << elem << "; dist: " << dist << endl;

            q.emplace(make_pair(elem, dist));
            memo.emplace(elem);
        }
    }
}


int sixth(bool second) {
	ifstream iss("inputs/input6");

	if (!iss) {
        cerr << "Unknown file" << endl;
        exit(1);
	}

    unordered_map<int, vector<int>> edges;

    while (iss) {
        string input;
        iss >> input;

        if (input == "")
            continue;

        auto nums = get_nums(input);
        for (int i = 1; i < nums.size(); ++i) {
            emplace_if(edges, nums[0], nums[i]);
            emplace_if(edges, nums[i], nums[0]);
        }
    }

    if (!second)
        return calc_first(edges);

    // Test
    // const int r1 = 11;
    // const int c1 = 20;
    // const int r2 = 10;
    // const int c2 = 22;
    // const int r3 = 12;
    // const int c3 = 20;

    // Task
    const int r1 = 47;
    const int c1 = 30;
    const int r2 = 29;
    const int c2 = 59;
    const int r3 = 56;
    const int c3 = 35;
    



    // Just to be sure, that everything is fine
    /*
    int dist_1_2 = calc_dist(edges, 1, 2);
    int dist_1_3 = calc_dist(edges, 1, 3);
    int dist_2_3 = calc_dist(edges, 2, 3);
    cout << coord_dist(r1, c1, r2, c2) << ' ';
    cout << coord_dist(r1, c1, r3, c3) << ' ';
    cout << coord_dist(r2, c2, r3, c3) << ' ';
    int mul = coord_dist(r1, c1, r2, c2) / dist_1_2;

    assert(coord_dist(r1, c1, r3, c3) == dist_1_3 * mul);
    assert(coord_dist(r2, c2, r3, c3) == dist_2_3 * mul);
    */

    /*
    int dist_1_2026 = calc_dist(edges, 1, 2026);
    int dist_2_2026 = calc_dist(edges, 2, 2026);

    int y = (r2 + c2 - dist_2_2026 - r1 - c2 - dist_1_2026) / 2;
    int x = r1 + c2 - y - dist_1_2026;

    cout << x << ',' << y;
    */


    /*
    dist 1 -> 2 = 47
    dist 1 -> 3 = 14
    dist 2 -> 3 = 51

    dist 1 -> 2026 = 29
    dist 2 -> 2026 = 18
    dist 3 -> 2026 = 33
    */

    vector<pair<int, int>> corner_dist;
    for (const auto &pair : edges)
        if (pair.second.size() == 2)
            corner_dist.emplace_back(make_pair(pair.first, -1));
    
    
    // cout << calc_dist(edges, 1, 2026) << ' ';
    // cout << calc_dist(edges, 2, 2026) << ' ';
    // cout << calc_dist(edges, 3, 2026) << ' ';

    //    1 to corners: 98 17; 1145 31; 495 49; 1414 63;
    //    2 to corners: 98 64; 1145 42; 495 38; 1414 16;
    //    3 to corners: 98 13; 1145 45; 495 35; 1414 67;
    // 2026 to corners: 98 46; 1145 30; 495 50; 1414 34;
    /*
    for (int i = 0; i < 4; ++i) {
        corner_dist[i].second = calc_dist(edges, 2026, corner_dist[i].first);
        cout << corner_dist[i].first << ' ' << corner_dist[i].second << "; ";
    }
    */

    /*
    layer for: 1 = 4
    layer for: 2 = 7
    layer for: 3 = 4
    layer for: 2026 = 12
    layer for: 930 = 20
    */
    /*
    for (int i : {1, 2, 3, 2026, 930}) {
        cout << "layer for: " << i << " = " << calc_layer(edges, i) << endl;
    }
    */

    // for (int elem : {98, 1145, 495, 1414}) {
    //     cout << calc_dist(edges, biggest, elem) << ' ';
    // }

    // for (int elem : {1, 2, 3}) {
    //     cout << calc_dist(edges, 2026, elem) << ' ';
    // }

    cout << "495 -> 98" << endl;
    find_coord_diff(edges, 495, 98);

    cout << "495 -> 1414" << endl;
    find_coord_diff(edges, 495, 1414);

    /*
    Other calculated manually from this kind of output:
    98, 495, 1145, 1414 (corners)
    495 -> 98
    elem: 3; dist: 4
    elem: 1; dist: 13
    elem: 2026; dist: 28
    elem: 2; dist: 31

    495 -> 1414
    elem: 2; dist: 7
    elem: 2026; dist: 22
    elem: 3; dist: 31
    elem: 1; dist: 36


    dist      4 13 28 31
    elem row 56 47 32 29
    we see the pattern, if dist bigger on some value,
    then elem row must be smaller. That's how row coord for 2026 is 32.

    The same idea for another iteration (column)
    dist      7 22 31 36
    elem col 59 44 35 30
    so target column (2026) is 44
      
    Answer "32,44"

    other helper elements we can find directly from this code.
    I can organize and optimize it, but I do not want to do it :)
    The task was solve the problem in acceptable time without AI, I do it.
    
    > Or maybe we still need code, because we want to have a solution for it...
    > No, I do not care (at least for now :D)
    */
    
    // cout << edges[1].size() << ' ' << edges[2].size() << ' ' << edges[3].size() << endl;
    // cout << dist_1_2 << ' ' << dist_1_3 << ' ' << dist_2_3 << endl;


    cout << endl;
    return 0;
}