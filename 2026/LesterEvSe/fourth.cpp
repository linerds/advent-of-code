#include <ios>
#include <iostream>
#include <fstream>
#include <cstdlib>

#include "tools.hpp"

using namespace std;

bool check_pattern(const string &input, string &pattern) {
    const size_t pn = pattern.size();
    
    for (int i = 0; i < input.size(); ++i) {
        if (input[i] == '?') continue;

        int pi = i % pn;
        if (pattern[pi] == '?')
            pattern[pi] = input[i];
        else if (input[i] != pattern[pi])
            return false;
    }

    return true;
}

int another_try(const string &input) {
    const int size = input.size();

    for (int i = 1; i < size; ++i) {
        string substr = input.substr(0, i);

        if (check_pattern(input, substr))
            return i;
    }
    
    return size;
}

int fourth(bool second) {
	ifstream iss("inputs/input4");

	if (!iss) {
        cerr << "Unknown file" << endl;
        exit(1);
	}

    int res = 0;
    if (!second) {
        while (iss) {
            string input;
            iss >> input;

            if (input == "")
                continue;

            //int curr = 100;
            int curr = another_try(input);
            res += curr;
        }
    } else {
        string overall = "";

        while (iss) {
            string input;
            iss >> input;
            overall += input;
        }

        res = another_try(overall);
    }

    cout << endl;
    return res;
}
