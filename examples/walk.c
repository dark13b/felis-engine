#include <stdio.h>
#include <assert.h>
#include <math.h>
#include "felis.h"

int main(void){
    Felis *cat = felis_create();
    float joints[120], info[4];
    uint8_t paws[4];
    assert(cat && !felis_step(NULL));
    assert(!felis_load_rig(cat, -1));
    assert(felis_load_rig(cat, 1));
    assert(felis_load_profile(cat, 0.32f, 0.032f));
    assert(felis_set_environment(cat, 0.055f, true));
    while(felis_advance_001(cat)){}
    assert(felis_get_pose(cat,joints));
    assert(felis_get_contacts(cat,paws));
    assert(felis_get_diagnostics(cat,info));
    assert(info[0]==1800 && fabs(joints[0]-2)<0.001 && fabs(joints[2]+1.28)<0.001);
    printf("Final XYZ %.4f %.4f %.4f\n", joints[0], joints[1], joints[2]);
    assert(felis_set_intent(cat,0.2f,0,0,0));
    assert(felis_step(cat));
    felis_destroy(cat);
    return 0;
}
