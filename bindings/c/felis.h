#pragma once
#include <stdbool.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
/* Use distinct handles across threads. Free a handle exactly once. Null
   inputs return false. Output buffers must be valid for their full size. */
typedef struct Felis Felis;
Felis *felis_create(void);
void felis_destroy(Felis *);
/* Uniform reference rig scale, resets the simulation. */
bool felis_load_rig(Felis *, float scale);
bool felis_load_profile(Felis *, float stride, float lift);
bool felis_set_environment(Felis *, float height, bool remember);
bool felis_set_intent(Felis *, float speed, float turn, float look, float sit);
bool felis_step(Felis *); /* 1/120 second */
bool felis_advance_001(Felis *);
/* XYZ metres, Y up. Root, spine[7], neck, head, legs[4][4], tail[14]. */
bool felis_get_pose(const Felis *, float xyz[120]);
bool felis_get_contacts(const Felis *, uint8_t lf_rf_lh_rh[4]);
bool felis_get_diagnostics(const Felis *, float tick_yaw_phase_memory[4]);
#ifdef __cplusplus
}
#endif
