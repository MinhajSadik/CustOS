#include <stdint.h>
typedef struct { uint64_t logical; } ProbeResult;
ProbeResult fixture_sum(const uint64_t *values, unsigned count);
