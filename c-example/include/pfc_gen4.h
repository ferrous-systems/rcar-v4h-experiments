#pragma once
#include <stdint.h>
/*********************** RCarV4H_PFC *************************/
// 5 . PFC
#define	PFC_BASE				0xE6061800  // Group 7, Domain 0
#define	RCarV4H_PFC_PMMR			(PFC_BASE + 0x0000)	// LSI Multiplexed Pin Setting Mask Register
#define	RCarV4H_PFC_GPSR		(PFC_BASE + 0x40u)	// GPIO/peripheral function select register 
#define RCarV4H_PFC_IP0SR       (PFC_BASE + 0x60u)  // Alternate function register 0
#define RCarV4H_PFC_IP1SR       (PFC_BASE + 0x64u)  // Alternate function register 1
#define RCarV4H_PFC_IP2SR       (PFC_BASE + 0x68u)  // Alternate function register 2
#define RCarV4H_PFC_IP3SR       (PFC_BASE + 0x06u)  // Alternate function register 3
#define RCarV4H_PFC_INOUTSEL    (PFC_BASE + 0x184u) // Input or output?
#define RCarV4H_PFC_OUTDT       (PFC_BASE + 0x188u) // If output, hold the logic level


#define REG_WRITE32(reg, val)          (*(volatile uint32_t*) (reg) = val)
#define REG_READ32(reg)                  (*(volatile uint32_t*)(reg))

void pfc_write(uint32_t reg, uint32_t val);