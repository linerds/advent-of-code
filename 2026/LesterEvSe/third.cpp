#include <ios>
#include <iostream>
#include <fstream>
#include <cstdlib> // for exit func
#include <unordered_map>
#include <map>
#include <vector>

#include "tools.hpp"

int third() {
	std::ifstream iss("inputs/input3", std::ios_base::in);

	if (!iss) {
        std::cerr << "Unknown file" << std::endl;
        exit(1);
	}


    while (iss) {
        std::string input;
        iss >> input;
        std::cout << input << std::endl;

    }
    

    return 0;
}