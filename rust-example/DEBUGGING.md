# Debugging the R-Car V4H

## E2 Studio

We are running code on Realtime Core Cluster 0, equipped with a dual-core lockstep Cortex-R52.

![Setup Page 1](./images/setup1.png)

![Setup Page 2](./images/setup2.png)

![Setup Page 3](./images/setup3.png)

![Setup Page 4](./images/setup4.png)

![Setup Page 5](./images/setup5.png)

![Setup Page 6](./images/setup6.png)

![Setup Page 7](./images/setup7.png)

![Setup Page 8](./images/setup8.png)

## defmt

Logs encoded with [`defmt`](https://defmt.ferrous-systems.com) are sent to the mini-USB port on the WhiteHawk. This uses an FTDI chip which exports two COM ports - use the higher numbered of the two. A command line this should work:

```bash
defmt-print -w -e ./target/armv8r-none-eabihf/debug/gic_timer serial --baud 921600 --path COM6
```

Adjust `COM6` to match the appropriate serial device (e.g. `/dev/ttyUSB2` on Linux, or similar). Also the filename `gic_timer` if you are loading a different example into the board.

The `-w` means it will automatically restart every time the `gic_timer` file is updated, so you can just leave this running in a terminal. Just remember to restart the debugging session after a `cargo build` otherwise the board will be using the old `defmt` log IDs and `defmt-print` will be using the new ones, and you'll get weird output.


