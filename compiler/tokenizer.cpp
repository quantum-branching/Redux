#include "utils.hpp"

typedef Vector<String> Expression;

Expression tokenize(const String &str) {
    Expression tokens;
    size_t start = 0;
    size_t end = str.find(' ');

    while (end != std::string::npos) {
        tokens.push_back(str.substr(start, end - start));
        start = end + 1;
        end = str.find(' ', start);
    }
    
    tokens.push_back(str.substr(start));
    return tokens;
}

