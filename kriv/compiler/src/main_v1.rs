use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = kriv::driver::run_cli_v1(&args);
    ExitCode::from(code)
}
