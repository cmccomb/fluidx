# fluidx cookbook

Run the recipe from a checkout of this crate. The Rust source shows the
inputs, calculation, and numerical checks.

## Flow split between parallel pipes

### Problem

Find the flow through each pipe between two pressure-controlled reservoirs.

### Run

```sh
cargo run --locked --example parallel_pipes
```

[Runnable Rust source](examples/parallel_pipes.rs)

### Inputs and units

The reservoirs are at equal elevation with a pressure difference of
10 kPa. The branch resistances are 1e9 and 2e9 Pa·s/m³.

### Expected results

The branches carry 0.6 and 0.3 L/min, respectively. The example checks
each branch against its own pressure drop and resistance.

### How it works

The two branches share both endpoint pressures. Compute each flow as
`Δp / resistance`, with positive flow from the high-pressure reservoir
to the low-pressure reservoir.

### Combine with EngX

Convert solved flow to a coolant mass flow in the
[resistive flow heater](https://github.com/cmccomb/engx/blob/main/examples/resistive_flow_heater.md), or pass solved
discharge pressure to the [motor-driven pump](https://github.com/cmccomb/engx/blob/main/examples/motor_driven_pump.md).
