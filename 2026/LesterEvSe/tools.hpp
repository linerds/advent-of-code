#pragma once

#include <string>
#include <vector>
#include <unordered_set>

void print_vec(const std::vector<int> &vec);
void print_graph(const std::vector<std::unordered_set<int>> &edges);

bool is_int(const std::string &str);
int my_stoi(const std::string &str, int from, int len);
bool in_vec(const std::vector<int> &vec, int target);

int first();
int second(bool first_part);
int third(bool first);
int fourth(bool second);
int sixth(bool second);