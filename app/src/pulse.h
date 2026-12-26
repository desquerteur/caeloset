#pragma once
#include "rust/cxx.h"

// Blocking facade for the audio worker only. No shell, system bus or remote server.
rust::String pulse_snapshot() noexcept;
