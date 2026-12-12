#ifndef DEBIC_HOST_H
#define DEBIC_HOST_H

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Copies /etc/os-release's ID value to output. Returns 1 when found, else 0. */
int debic_cpp_distribution_id(char *output, size_t capacity);

#ifdef __cplusplus
}
#endif

#endif
