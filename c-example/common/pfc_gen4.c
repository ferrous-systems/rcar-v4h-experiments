#include "pfc_gen4.h"

void pfc_write(uint32_t reg, uint32_t val)
{
    uint32_t mask;
    switch (reg)
    {
    case RCarV4H_PFC_GPSR:
    case RCarV4H_PFC_IP0SR:
    case RCarV4H_PFC_IP1SR:
    case RCarV4H_PFC_IP2SR:
    case RCarV4H_PFC_IP3SR:
        /* code */
        mask = ~val;
        REG_WRITE32(RCarV4H_PFC_PMMR, mask);
        REG_WRITE32(reg, val);
        break;
    
    default:
        REG_WRITE32(reg, val);
        break;
    }
}