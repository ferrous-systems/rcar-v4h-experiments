# Rust Demo for the Rensas R-Car V4H SoC

This is a demonstration of bare-metal Rust code running on the Renesas R-Car V4H platform.

The demo is built for the Renesas Whitehawk evaluation board, which
features an [Renesas R8A779G0LA01BA SoC]. This SoC includes:

* Four Arm Cortex-A76 cores at 1.8 GHz, as two dual-core clusters
* Six Arm Cortex-R52 cores at 1.4 GHz, as three clusters of two lockstep pairs
* 32K I-Cache and 32K D-Cache for each Cortex-R52 pair (with ECC)
* 3x 32K tightly-coupled memories on each Cortex-R52 pair (all with ECC)

[Renesas R8A779G0LA01BA SoC]: https://www.renesas.com/en/products/r-car-v4h/part-details/r8a779g2la01ba-g9

This demo runs from RAM on the first Cortex-R52 lockstep pair. It initialises
the MPU, checks the PLL configuration, and prints to a debug console inside the
TRACE32 IDE using the Arm DCC protocol.

## Requirements

* Rust
* Lauterbach's TRACE32 for Arm
* Lauterbach PowerView X50
* The Renesas Whitehawk Board

You also be able to load the firmware into RAM using Renesas E2 Studio for
R-Car, or any other JTAG programmer compatible with the R-Car V4H platform.

## Compilation

To compile the examples, run:

```bash
rustup target add armv8r-none-eabihf
cargo build
```

## Debugging

To load and debug the examples, execute the
[`./t32-scripts/start-r8a779g2-rtt0.cmm`](./t32-scripts/start-r8a779g2-rtt0.cmm)
script in TRACE32 for Arm. You can modify the script to select which binary to load
and run.

## Minimum Supported Rust Version (MSRV)

This crate is guaranteed to compile on Rust 1.92 and up. It *might*
compile with older versions but that may change in any new patch release.

It uses the `armv8r-none-eabihf` target which is available in Ferrocene through
criticalup. The target is also available in upstream Rust via `rustup`.

## Licence

```text
Copyright (c) Ferrous Systems, 2026
Copyright (c) Renesas, 2015-2026
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

- Redistributions of source code must retain the above copyright notice,
    this list of conditions and the following disclaimer.

- Redistributions in binary form must reproduce the above copyright
    notice, this list of conditions and the following disclaimer in the
    documentation and/or other materials provided with the distribution.

- Neither the name of Renesas nor the names of its contributors may be
    used to endorse or promote products derived from this software without
    specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" 
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE
LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
POSSIBILITY OF SUCH DAMAGE.
```

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you shall be licensed as above, without any
additional terms or conditions.
