#ifndef DEBIC_PATH_H
#define DEBIC_PATH_H

#ifdef __cplusplus
extern "C" {
#endif

/* Returns 1 for a non-empty relative path without '.' or '..' components. */
int debic_c_validate_relative_path(const char *path);

#ifdef __cplusplus
}
#endif

#endif
