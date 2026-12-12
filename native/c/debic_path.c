#include "debic_path.h"

int debic_c_validate_relative_path(const char *path) {
    const char *component_start;
    const char *cursor;

    if (path == 0 || path[0] == '\0' || path[0] == '/') {
        return 0;
    }

    component_start = path;
    for (cursor = path;; ++cursor) {
        const char current = *cursor;

        if (current == '\0' || current == '/') {
            const unsigned long component_length = (unsigned long)(cursor - component_start);

            if (component_length == 0UL) {
                return 0;
            }
            if (component_length == 1UL && component_start[0] == '.') {
                return 0;
            }
            if (component_length == 2UL && component_start[0] == '.' && component_start[1] == '.') {
                return 0;
            }
            if (current == '\0') {
                break;
            }
            component_start = cursor + 1;
        } else if ((unsigned char)current < 0x20U || current == 0x7f) {
            return 0;
        }
    }

    return 1;
}
