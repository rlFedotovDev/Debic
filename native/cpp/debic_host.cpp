#include "debic_host.h"

#include <cstring>
#include <fstream>
#include <string>

int debic_cpp_distribution_id(char *output, size_t capacity) {
    if (output == nullptr || capacity == 0U) {
        return 0;
    }

    output[0] = '\0';
    std::ifstream release_file("/etc/os-release");
    if (!release_file.is_open()) {
        return 0;
    }

    std::string line;
    while (std::getline(release_file, line)) {
        if (line.rfind("ID=", 0U) != 0U) {
            continue;
        }

        std::string value = line.substr(3U);
        if (value.size() >= 2U &&
            ((value.front() == '"' && value.back() == '"') ||
             (value.front() == '\'' && value.back() == '\''))) {
            value = value.substr(1U, value.size() - 2U);
        }

        if (value.empty() || value.size() >= capacity) {
            return 0;
        }

        std::memcpy(output, value.c_str(), value.size());
        output[value.size()] = '\0';
        return 1;
    }

    return 0;
}
