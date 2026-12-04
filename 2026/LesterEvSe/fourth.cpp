#include <ios>
#include <iostream>
#include <fstream>
#include <cstdlib>
#include <vector>

#include "tools.hpp"

using namespace std;


/*
roygbv colors

rgbrgbrgbr -> rgb (3)
?rv -> (v)rv 
o??v???y -> (o)vy(v)oov(y)
??bg?v?? -> bv(bg)b(v)bg
??b????? -> only b
??? -> whatever we want (1)
*/

/*
7
rgbrgbv

*/

// b???v
// bvobv

/*
hardcoded => just find longest subsequence
all ? => 1
one letter => 1
two letters => 2 or 3
*/

int calc_sequence(const string &input) {
    // len must be 1 or more
    int curr = 0;
    int len = 1;

    for (int i = 1; i < input.size(); ++i) {
        //cout << curr << ' ' << len << ' ' << input[i] << endl;
        if (input[i] == input[curr]) {
            ++curr;
            curr %= len;
            continue;
        } else if (input[i] == input[0]) {
            curr = 1;
            len = i;
        } else {
            curr = 0;
            len = i+1;
        }
    }

    return len;
}

static const string COLORS = "roygbv";

void calc_minimum(string &input, int s, int &res) {
    if (s == input.size()) {
        res = min(calc_sequence(input), res);
        return;
    } else if (input[s] != '?') {
        calc_minimum(input, s+1, res);
        return;
    }

    for (char ch : COLORS) {
        input[s] = ch;
        calc_minimum(input, s+1, res);
    }
    
    input[s] = '?';
}

void test() {
    vector<string> test {
        "rgbrgbrgbr",
        "rgbrgbrgbrv",
        "rgbvrgbrgbr",
        "vrv",
        "ovyvoovy",
        "bvbgbvbg",
        "bbbbbbbb",
        "bvobv"
    };

    vector<int> expected { 3, 11, 10, 2, 5, 4, 1, 3};

    for (int i = 0; i < test.size(); ++i) {
        int seq = calc_sequence(test[i]);
        cout << seq << ' ' << (seq == expected[i]) << endl;
    }
}

int fourth(bool second) {
	ifstream iss("inputs/input4");

	if (!iss) {
        cerr << "Unknown file" << endl;
        exit(1);
	}

    // min len = 2
    // max len = 8

    int res = 0;

    while (iss) {
        string input;
        iss >> input;

        if (input == "")
            continue;
        
        int curr = 100;
        calc_minimum(input, 0, curr);
        cout << curr << ' ';
        res += curr;
    }

    cout << endl;
    return res;
}
