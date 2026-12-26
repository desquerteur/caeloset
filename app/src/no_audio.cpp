// The preview has no audio transport or libpulse dependency.
#include "pulse.h"

rust::String pulse_snapshot() noexcept {
    return rust::String("{}");
}
