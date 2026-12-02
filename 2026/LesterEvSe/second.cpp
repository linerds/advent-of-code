#include <ios>
#include <iostream>
#include <fstream>
#include <cstdlib> // for exit func
#include <unordered_map>
#include <vector>

#include "tools.hpp"

using namespace std;

int second(bool first_part) {
	std::ifstream iss("input2");

	if (!iss) {
        std::cerr << "Unknown file" << std::endl;
        exit(1);
	}

    std::string input;
    iss >> input;

    std::string pattern = "roygbv";
    const size_t n = pattern.size();
    std::unordered_map<char, std::unordered_map<char, int>> memo;

    for (int i = 0; i < n; ++i)
        for (int j = 0; j < n; ++j) {
            int dist;
            
            if (i < j) dist = j - i;
            else if (i > j) dist = j - i + 6;
            else dist = 6;

            memo[pattern[i]][pattern[j]] = dist;
        }
    
    /*
    for (char ch1 : pattern) {
        std::cout << ch1 << ": ";
        for (char ch2 : pattern)
            std::cout << ch2 << ' ' << memo[ch1][ch2] << ' ';
        
        std::cout << std::endl;
    }
    */

    if (first_part) {
        /*
        // Other tests, because something went wrong
        roygbv 11
        vbgyor 30
        vvvvvv 35
        */

        int res = 0;
        char curr = pattern[0];

        for (char ch : input) {
            res += memo[curr][ch];
            curr = ch;
        }
        
        std::cout << std::endl;
        return res;
    }

    unordered_map<char, int> count;
    for (char ch : input)
        ++count[ch];

    string new_pattern = "rvbgyo";
    /*
    for (char ch : new_pattern)
        cout << ch << ' ' << count[ch] << "; ";
    cout << endl;
    */

    int res = 0;
    char curr = new_pattern[0];

    for (char ch : new_pattern) {
        if (!count[ch])
            continue;

        bool minus_one = false;
        if (curr != ch) {
            res += memo[curr][ch];
            curr = ch;
            minus_one = true;
        }

        res += (count[ch] - minus_one) * n;
    }

    // pattern -> "roygbv"
    /*
    vrvbvg -> rvvvbg 33
    groovyyoyo -> rooooyyygv -> r  55
    roygbvroygbvroygbv -> rrrvvvbbbgggyyyooo ->  103
    */

    std::cout << std::endl;
    return res;
}