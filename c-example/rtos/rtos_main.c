/*
 * Copyright (c) 2015-2018, Renesas Electronics Corporation
 * All rights reserved.
 *
 * Redistribution and use in source and binary forms, with or without
 * modification, are permitted provided that the following conditions are met:
 *
 *   - Redistributions of source code must retain the above copyright notice,
 *     this list of conditions and the following disclaimer.
 *
 *   - Redistributions in binary form must reproduce the above copyright
 *     notice, this list of conditions and the following disclaimer in the
 *     documentation and/or other materials provided with the distribution.
 *
 *   - Neither the name of Renesas nor the names of its contributors may be
 *     used to endorse or promote products derived from this software without
 *     specific prior written permission.
 *
 * THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" 
 * AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
 * IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
 * ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE
 * LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
 * CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
 * SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
 * INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
 * CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
 * ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
 * POSSIBILITY OF SUCH DAMAGE.
 */

/**
 * @file rtos_main.c
 * @author Shubham Paul (shubham.paul.wm@renesas.com)
 * @brief A simple "blinky" example that outputs some message on UART (CN10) 
 * 		  and toggles LED1,LED2 and LED3 on the V4H Whitehawk board.
 *        The "dummy rtos" project from rcar-xos v3.15.0 was adpated to enable blinky. 
 * @version 0.1 Minimal template
 * @date 2026-01-07
 * 
 * @copyright Copyright (c) 2026, Renesas Electronics Corporation
 * 
 */


#include <stdint.h>
#include "scif.h"
#include "pfc_gen4.h" // PFC - Pin Function Controller (GPIO)


/************************************************************************************************/
/*	Definitions																					*/
/************************************************************************************************/


/************************************************************************************************/
/*	Unions																						*/
/************************************************************************************************/


/************************************************************************************************/
/*	Structs																						*/
/************************************************************************************************/


/************************************************************************************************/
/*	Globals																						*/
/************************************************************************************************/


/************************************************************************************************/
/*	Macros																						*/
/************************************************************************************************/
#define DELAY			for (i = 0; i < 0x00200000U; i++);


/************************************************************************************************/
/*	Prototypes																					*/
/************************************************************************************************/
uint32_t rtos_main(void);

void led_init()
{
	uint32_t tmp;
	tmp = REG_READ32(RCarV4H_PFC_GPSR);
	tmp &= ~(0x07u); // 0: GPIO, 1: Peripheral
	pfc_write(RCarV4H_PFC_GPSR, tmp); // GP7[0,1,2] = gpio
	tmp = REG_READ32(RCarV4H_PFC_INOUTSEL);
	tmp |= 0x07; // 0: Input, 1: Output
	pfc_write(RCarV4H_PFC_INOUTSEL, tmp); // GP7[0,1,2] = output pin
}
uint32_t rtos_main(void)
{
	volatile uint32_t i, tmp;
	for (i = 0; i < 0x02000000U; i++) {
	};

	scif_init();
	led_init();
	PutStr("---------------- Dummy RTOS begin ---------------",1);
	while(1)
	{
		PutStr("LED ON",1);
		tmp = REG_READ32(RCarV4H_PFC_OUTDT); // Read the output state
		tmp ^= (0x07u);
		pfc_write(RCarV4H_PFC_OUTDT, tmp); // Toggle
		DELAY;
		PutStr("LED OFF", 1);
		tmp = REG_READ32(RCarV4H_PFC_OUTDT);
		tmp ^= (0x07u);
		pfc_write(RCarV4H_PFC_OUTDT, tmp);
		DELAY;
	}

	PutStr("  ",1);
	PutStr("Hello Dummy RTOS Program",1);
	PutStr("Dummy RTOS Program boot end",1);

	return 0U;
}
