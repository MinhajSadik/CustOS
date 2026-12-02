#include "probe.h"
ProbeResult fixture_sum(const uint64_t *values, unsigned count) {
    ProbeResult result = {0};
    for (unsigned i = 0; i < count; ++i) {
        result.logical += values[i];
    }
    return result;
}
