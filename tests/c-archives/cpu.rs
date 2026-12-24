//! Says whether this processor has an x86-64 level. Usage: `cpu <baseline|x86-64-v3|x86-64-v4>`.
//! Exit code 0: the level is present. Exit code 1: it is not. Exit code 2: bad argument.

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has(level: &str) -> Option<bool> {
    let v3 = std::arch::is_x86_feature_detected!("avx")
        && std::arch::is_x86_feature_detected!("avx2")
        && std::arch::is_x86_feature_detected!("bmi1")
        && std::arch::is_x86_feature_detected!("bmi2")
        && std::arch::is_x86_feature_detected!("f16c")
        && std::arch::is_x86_feature_detected!("fma")
        && std::arch::is_x86_feature_detected!("lzcnt")
        && std::arch::is_x86_feature_detected!("movbe");
    match level {
        "baseline" => Some(true),
        "x86-64-v3" => Some(v3),
        "x86-64-v4" => Some(
            v3 && std::arch::is_x86_feature_detected!("avx512f")
                && std::arch::is_x86_feature_detected!("avx512bw")
                && std::arch::is_x86_feature_detected!("avx512cd")
                && std::arch::is_x86_feature_detected!("avx512dq")
                && std::arch::is_x86_feature_detected!("avx512vl"),
        ),
        _ => None,
    }
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has(level: &str) -> Option<bool> {
    (level == "baseline").then_some(true)
}

fn main() {
    let level = std::env::args().nth(1).unwrap_or_default();
    match has(&level) {
        Some(true) => println!("{level}: present"),
        Some(false) => {
            println!("{level}: absent");
            std::process::exit(1);
        }
        None => {
            eprintln!("unknown level {level}");
            std::process::exit(2);
        }
    }
}
