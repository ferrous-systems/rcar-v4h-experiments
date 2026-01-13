# Minimal blinky example for R8A779G-CR52

A minimal gcc and Makefile based project to build a "blinky" example and load it via Lauterbach E40.

This example has
- Linker file `rtos/rtos.ld`
- Startup code `rtos/rtos.s`
- Basic peripheral: SCIF (UART) and PFC (GPIO)
- Blinky application: 
    - Sets up LED1 (GP7_00), LED2 (GP7_01), LED3 (GP7_02) as GPIO output on the V4H Whitehawk board
    - Toggles these LEDs
    - Print the state of the LEDs on UART @921600 bps


## Cross compilation

1. Download GCC arm-none-eabi- toolchain. `gcc-arm-none-eabi-10.3-2021.10` was used for this project.
2. Navigate to this folder.
3. Invoke the make command with `CROSS_COMPILE=/path/to/gcc-arm-none-eabi-10.3-2021.10/bin/arm-none-eabi- make`
4. The following binaries would be generated on successful compilation:
    1. dummy_rtos.bin
    2. dummy_rtos.elf 
    3. dummy_rtos.srec
    4. dummy_rtos.map 
    5. dummy_rtos.dump
5. To clean build: `make clean`

## Loading the binary through Lauterbach

1. Connect the 20-pin JTAG connector to CN1 connector on the WhiteHawk board (next to the Fan). Power up the debugger and connect it to your computer.
2. Connect a micro-USB cable to CN10 (For UART logs)
3. Launch Trace32. 
4. Go to File -> Open File.
5. Navigate to locate this file `hello_blinky_lauterbach_script.cmm` on the same folder as this README.
6. Edit the cmm file to point it to the correct location of `dummy_rtos.elf`. Look for `data.load.elf "path/to/dummy_rtos.elf"`
7. Open the uart console @921600 bps with your choice of terminal. Example: `sudo picocom /dev/ttyUSB0 -b 921600`
8. Click on "Do". This will reset the board. Immidiately interrupt the UBoot to prevent Linux from booting up.
9. The debugger should stop at `rtos_main`. You should see `stopped at breakpoint` near bottom right of the Trace32 window.
10. Click on the "Go" icon. LED1,LED2 & LED3 should blink and you should see their states printed on the UART console.