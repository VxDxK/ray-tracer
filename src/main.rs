use ray_tracer::{ balls_scene, lights_scene, render, RenderConfig };
use std::env;
use std::process::ExitCode;

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| (a == "-h" || a == "--help")) {
        println!("Usage: ray-tracer [output.ppm] [width] [samples] [lights|balls]\n\nDefaults: image.ppm 400 30 lights\nOutput is ASCII PPM (P3), viewable by most image tools.");
        return Ok(());
    }
    let output = args.first().map(String::as_str).unwrap_or("image.ppm");
    let width = parse_arg(&args, 1, 400usize, "width")?;
    let samples = parse_arg(&args, 2, 30usize, "samples")?;
    let scene_name = args.get(3).map(String::as_str).unwrap_or("lights");
    if width == 0 || samples == 0 {
        return Err("width and samples must be greater than zero".into());
    }
    let aspect = 16.0 / 9.0;
    let (camera, world, background) = match scene_name {
        "lights" => lights_scene(aspect),
        "balls" => balls_scene(aspect),
        other => {
            return Err(format!("unknown scene '{other}'; choose 'lights' or 'balls'"));
        }
    };
    let height = (((width as f64) / aspect).round() as usize).max(1);
    let image = render(
        &(RenderConfig { width, height, samples, max_depth: 20, seed: 1 }),
        &camera,
        &world,
        background
    );
    image.write_ppm(output)?;
    println!("Wrote {}x{} image to {}", width, height, output);
    Ok(())
}

fn parse_arg<T: std::str::FromStr>(
    args: &[String],
    index: usize,
    default: T,
    name: &str
) -> Result<T, String> {
    match args.get(index) {
        Some(value) => value.parse().map_err(|_| format!("invalid {name}: {value}")),
        None => Ok(default),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}
