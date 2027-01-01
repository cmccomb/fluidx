use fluidx::{FluidError, PipeNetwork};

fn main() -> Result<(), FluidError> {
    let delta_p = 10_000.0;
    let mut network = PipeNetwork::new();
    let upstream = network.add_junction();
    let downstream = network.add_junction();
    network.set_pressure(upstream, Some(delta_p))?;
    network.set_pressure(downstream, Some(0.0))?;
    let resistances = [1e9, 2e9];
    let branches = [
        network.add_pipe(upstream, downstream, resistances[0])?,
        network.add_pipe(upstream, downstream, resistances[1])?,
    ];
    network.evaluate()?;

    for (branch, resistance) in branches.into_iter().zip(resistances) {
        let flow = network.pipe_result(branch).unwrap().flow;
        assert!((flow - delta_p / resistance).abs() < 1e-12);
        println!(
            "Resistance {resistance:.1e} Pa·s/m³ -> {:.3} L/min",
            flow * 60_000.0
        );
    }
    Ok(())
}
