// Pure parser for Windows PDH GPU Engine and GPU Adapter Memory instance names.
// Format: pid_1234_luid_0x00000000_0x00012345_phys_0_eng_0_engtype_3D

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GpuEngineInstance {
    pub pid: u32,
    pub luid: String,
    pub engtype: String,
}

#[derive(Debug, Default)]
pub struct GpuAggregate {
    pub adapter_usage: HashMap<String, f32>,
    pub pid_engines: HashMap<u32, HashMap<String, f64>>,
}

pub fn parse_gpu_engine_instance(instance: &str) -> Option<GpuEngineInstance> {
    let mut pid: Option<u32> = None;
    let mut luid: Option<String> = None;
    let mut engtype: Option<String> = None;

    let parts: Vec<&str> = instance.split('_').collect();
    let mut i = 0;
    while i < parts.len() {
        match parts[i] {
            "pid" if i + 1 < parts.len() => {
                pid = parts[i + 1].parse::<u32>().ok();
                i += 2;
            }
            "luid" if i + 2 < parts.len() => {
                if let Some(norm) = normalize_luid_pair(parts[i + 1], parts[i + 2]) {
                    luid = Some(norm);
                }
                i += 3;
            }
            "engtype" if i + 1 < parts.len() => {
                engtype = Some(parts[i + 1..].join("_"));
                break;
            }
            _ => i += 1,
        }
    }

    Some(GpuEngineInstance {
        pid: pid?,
        luid: luid?,
        engtype: engtype.filter(|s| !s.is_empty())?,
    })
}

pub fn parse_luid_from_instance(instance: &str) -> Option<String> {
    let parts: Vec<&str> = instance.split('_').collect();
    for i in 0..parts.len() {
        if parts[i] == "luid" && i + 2 < parts.len() {
            return normalize_luid_pair(parts[i + 1], parts[i + 2]);
        }
    }
    None
}

fn normalize_luid_pair(high: &str, low: &str) -> Option<String> {
    let h = u32::from_str_radix(high.trim_start_matches("0x").trim_start_matches("0X"), 16).ok()?;
    let l = u32::from_str_radix(low.trim_start_matches("0x").trim_start_matches("0X"), 16).ok()?;
    Some(format!("0x{h:08x}_0x{l:08x}"))
}

pub fn aggregate_gpu_usage(samples: &[(String, f64)]) -> GpuAggregate {
    let mut adapter_engines: HashMap<String, HashMap<String, f64>> = HashMap::new();
    let mut pid_engines: HashMap<u32, HashMap<String, f64>> = HashMap::new();

    for (name, value) in samples {
        if !value.is_finite() || *value < 0.0 {
            continue;
        }
        let Some(parsed) = parse_gpu_engine_instance(name) else {
            continue;
        };
        let eng = parsed.engtype.to_ascii_lowercase();
        *adapter_engines
            .entry(parsed.luid)
            .or_default()
            .entry(eng.clone())
            .or_insert(0.0) += *value;
        *pid_engines
            .entry(parsed.pid)
            .or_default()
            .entry(eng)
            .or_insert(0.0) += *value;
    }

    let adapter_usage = adapter_engines
        .into_iter()
        .map(|(luid, engines)| {
            let max_eng = engines.into_values().fold(0.0_f64, f64::max);
            (luid, max_eng.clamp(0.0, 100.0) as f32)
        })
        .collect();

    GpuAggregate {
        adapter_usage,
        pid_engines,
    }
}

pub fn max_engine_pct(engines: &HashMap<String, f64>) -> f32 {
    engines
        .values()
        .copied()
        .fold(0.0_f64, f64::max)
        .clamp(0.0, 100.0) as f32
}

#[cfg(test)]
mod tests {
    use super::{aggregate_gpu_usage, parse_gpu_engine_instance, parse_luid_from_instance};

    #[test]
    fn parses_standard_gpu_engine_and_memory_instances() {
        let inst = "pid_4321_luid_0x00000000_0x00012AB3_phys_0_eng_0_engtype_3D";
        let parsed = parse_gpu_engine_instance(inst).expect("valid instance");
        assert_eq!(parsed.pid, 4321);
        assert_eq!(parsed.luid, "0x00000000_0x00012ab3");
        assert_eq!(parsed.engtype, "3D");

        let mem = "luid_0x00000000_0x00012AB3_phys_0";
        assert_eq!(parse_luid_from_instance(mem).as_deref(), Some("0x00000000_0x00012ab3"));
        assert!(parse_gpu_engine_instance("invalid_string").is_none());
    }

    #[test]
    fn aggregates_per_engine_takes_max_and_clamps_to_100() {
        let samples = vec![
            ("pid_100_luid_0x0_0x1_phys_0_eng_0_engtype_3D".into(), 62.5),
            ("pid_200_luid_0x0_0x1_phys_0_eng_0_engtype_3D".into(), 55.0),
            ("pid_100_luid_0x0_0x1_phys_0_eng_1_engtype_VideoDecode".into(), 20.0),
            ("pid_300_luid_0x0_0x2_phys_0_eng_0_engtype_Copy".into(), 14.0),
        ];
        let agg = aggregate_gpu_usage(&samples);
        assert_eq!(agg.adapter_usage["0x00000000_0x00000001"], 100.0);
        assert_eq!(agg.adapter_usage["0x00000000_0x00000002"], 14.0);
        assert_eq!(agg.pid_engines[&100]["3d"], 62.5);
        assert_eq!(agg.pid_engines[&100]["videodecode"], 20.0);
        assert_eq!(agg.pid_engines[&200]["3d"], 55.0);
    }

    #[test]
    fn skips_malformed_and_negative_samples() {
        let samples = vec![
            ("broken".into(), 50.0),
            ("pid_10_luid_0x0_0x1_phys_0_eng_0_engtype_3D".into(), -5.0),
            ("pid_10_luid_0x0_0x1_phys_0_eng_0_engtype_3D".into(), f64::NAN),
        ];
        let agg = aggregate_gpu_usage(&samples);
        assert!(agg.adapter_usage.is_empty());
        assert!(agg.pid_engines.is_empty());
    }
}
