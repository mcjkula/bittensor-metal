//! Comparison benchmark driver.
//!
//! Runs the Bittensor Metal Rust benchmark binary alongside the native Rust
//! comparator harness (`tests/bench/compare`, linked against the `link_root`
//! static archive) and the Node/PAPI comparator (`papi.mjs`), checks cross-
//! implementation checksum agreement, combines repeated suites, and emits
//! either schema-4 JSON or Markdown comparison tables.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

const DEFAULT_SUITE_COUNT: usize = 7;
const SAMPLES_PER_SUITE: usize = 31;
const DYNAMIC_GROUPS: [&str; 3] = [
    "storage_dynamic_raw",
    "storage_dynamic_same_task",
    "storage_dynamic_control",
];

const STAGED_FILES: [&str; 7] = [
    "Cargo.toml",
    "Cargo.lock",
    "build.rs",
    "src/main.rs",
    "package.json",
    "pnpm-lock.yaml",
    "papi.mjs",
];

const DYNAMIC_CASES: [&str; 6] = [
    "workflow.storage.system_account_100",
    "workflow.storage.system_account_1000",
    "workflow.storage.system_account_same_task_100",
    "workflow.storage.system_account_same_task_1000",
    "workflow.storage.system_account_control_100",
    "workflow.storage.system_account_control_1000",
];

struct Args {
    dynamic_system_account: bool,
    json: bool,
    metal_bench: PathBuf,
    metal_library: PathBuf,
    metal_source: PathBuf,
    metal_manifest: PathBuf,
    root: Option<PathBuf>,
    suites: usize,
}

struct StagedWorkspace {
    temp_root: PathBuf,
    workspace: PathBuf,
    toolchain: String,
}

impl Drop for StagedWorkspace {
    fn drop(&mut self) {
        let _ = Command::new("cargo")
            .arg(&self.toolchain)
            .args([
                "clean",
                "--manifest-path",
                &self.workspace.join("Cargo.toml").display().to_string(),
            ])
            .current_dir(&self.workspace)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let _ = fs::remove_dir_all(&self.temp_root);
    }
}

fn parse_toolchain_channel(contents: &str) -> Result<String, String> {
    for line in contents.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("channel") {
            let rest = rest.trim_start();
            if let Some(value) = rest.strip_prefix('=') {
                let value = value.trim();
                if let Some(channel) = value.strip_prefix('"').and_then(|v| v.strip_suffix('"')) {
                    if !channel.is_empty() {
                        return Ok(channel.to_owned());
                    }
                }
            }
        }
    }
    Err("rust-toolchain.toml does not declare a channel".to_owned())
}

fn read_toolchain_arg(root: &Path) -> Result<String, String> {
    let path = root.join("rust-toolchain.toml");
    let contents = fs::read_to_string(&path)
        .map_err(|err| format!("cannot read {}: {err}", path.display()))?;
    let channel = parse_toolchain_channel(&contents)?;
    Ok(format!("+{channel}"))
}

fn parse_args() -> Result<Args, String> {
    let mut dynamic_system_account = false;
    let mut json_output = false;
    let mut metal_bench: Option<PathBuf> = None;
    let mut metal_library: Option<PathBuf> = None;
    let mut metal_source: Option<PathBuf> = None;
    let mut metal_manifest: Option<PathBuf> = None;
    let mut root: Option<PathBuf> = None;
    let mut suites = DEFAULT_SUITE_COUNT;

    let mut iter = env::args_os().skip(1);
    while let Some(arg) = iter.next() {
        let text = arg.to_str().ok_or_else(|| "argument is not valid UTF-8".to_owned())?;
        match text {
            "--dynamic-system-account" => dynamic_system_account = true,
            "--json" => json_output = true,
            "--metal-bench" => {
                metal_bench = Some(PathBuf::from(
                    iter.next().ok_or_else(|| "missing value for --metal-bench".to_owned())?,
                ));
            }
            "--metal-library" => {
                metal_library = Some(PathBuf::from(
                    iter.next().ok_or_else(|| "missing value for --metal-library".to_owned())?,
                ));
            }
            "--metal-source" => {
                metal_source = Some(PathBuf::from(
                    iter.next().ok_or_else(|| "missing value for --metal-source".to_owned())?,
                ));
            }
            "--metal-manifest" => {
                metal_manifest = Some(PathBuf::from(
                    iter.next().ok_or_else(|| "missing value for --metal-manifest".to_owned())?,
                ));
            }
            "--root" => {
                root = Some(PathBuf::from(
                    iter.next().ok_or_else(|| "missing value for --root".to_owned())?,
                ));
            }
            "--suites" => {
                let raw = iter.next().ok_or_else(|| "missing value for --suites".to_owned())?;
                let parsed: usize = raw
                    .to_str()
                    .ok_or_else(|| "--suites value is not valid UTF-8".to_owned())?
                    .parse()
                    .map_err(|_| "--suites must be a positive integer".to_owned())?;
                if parsed == 0 {
                    return Err("--suites must be at least 1".to_owned());
                }
                suites = parsed;
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }

    Ok(Args {
        dynamic_system_account,
        json: json_output,
        metal_bench: metal_bench.ok_or_else(|| "missing required --metal-bench".to_owned())?,
        metal_library: metal_library.ok_or_else(|| "missing required --metal-library".to_owned())?,
        metal_source: metal_source.ok_or_else(|| "missing required --metal-source".to_owned())?,
        metal_manifest: metal_manifest
            .ok_or_else(|| "missing required --metal-manifest".to_owned())?,
        root,
        suites,
    })
}

fn locate_root(override_root: Option<PathBuf>) -> Result<PathBuf, String> {
    if let Some(path) = override_root {
        return fs::canonicalize(&path)
            .map_err(|err| format!("cannot canonicalize --root {}: {err}", path.display()));
    }
    let mut current = env::current_dir().map_err(|err| format!("cannot read cwd: {err}"))?;
    loop {
        if current.join("include/bittensor_metal.h").is_file()
            && current.join("tests/bench/compare/Cargo.toml").is_file()
        {
            return Ok(current);
        }
        if !current.pop() {
            return Err("cannot locate repository root containing include/bittensor_metal.h".to_owned());
        }
    }
}

fn run_json(
    program: &str,
    args: &[String],
    cwd: &Path,
    root: &Path,
    library: Option<&Path>,
) -> Result<Value, String> {
    let mut command = Command::new(program);
    command
        .args(args)
        .current_dir(cwd)
        .env("BITTENSOR_METAL_ROOT", root)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    if let Some(lib) = library {
        command.env("BITTENSOR_METAL_LIBRARY", lib);
    }
    let output = command
        .output()
        .map_err(|err| format!("failed to launch {program}: {err}"))?;
    if !output.status.success() {
        return Err(format!("{program} exited with status {}", output.status));
    }
    serde_json::from_slice(&output.stdout)
        .map_err(|err| format!("invalid JSON from {program}: {err}"))
}

fn tool_version(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|err| format!("failed to run {program}: {err}"))?;
    if !output.status.success() {
        return Err(format!("{program} exited with status {}", output.status));
    }
    String::from_utf8(output.stdout)
        .map(|text| text.trim().to_owned())
        .map_err(|err| format!("non-UTF-8 output from {program}: {err}"))
}

fn cpu_model() -> String {
    #[cfg(target_os = "macos")]
    {
        if let Ok(model) = tool_version("sysctl", &["-n", "machdep.cpu.brand_string"]) {
            if !model.is_empty() {
                return model;
            }
        }
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(cpuinfo) = fs::read_to_string("/proc/cpuinfo") {
            for line in cpuinfo.lines() {
                if let Some((_, rest)) = line.split_once(':') {
                    if line.starts_with("model name") {
                        return rest.trim().to_owned();
                    }
                }
            }
        }
    }
    env::consts::ARCH.to_owned()
}

fn host_platform() -> String {
    let os = tool_version("uname", &["-sr"]).unwrap_or_else(|_| env::consts::OS.to_owned());
    format!("{os}-{}", env::consts::ARCH)
}

fn sha256_file(path: &Path) -> Result<(String, u64), String> {
    let mut file = File::open(path)
        .map_err(|err| format!("cannot open {} for sha256: {err}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    let mut total = 0_u64;
    loop {
        let count = file
            .read(&mut buffer)
            .map_err(|err| format!("cannot read {}: {err}", path.display()))?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
        total += count as u64;
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        hex.push_str(&format!("{byte:02x}"));
    }
    Ok((hex, total))
}

fn file_record(path: &Path) -> Result<Value, String> {
    let (sha256, bytes) = sha256_file(path)?;
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or_default();
    Ok(json!({
        "name": name,
        "sha256": sha256,
        "bytes": bytes,
    }))
}

fn is_dynamic_group(group: &str) -> bool {
    DYNAMIC_GROUPS.contains(&group)
}

fn metal_rows(
    benchmark: &Path,
    cases: &[&str],
    root: &Path,
) -> Result<Vec<Map<String, Value>>, String> {
    let cli_args: Vec<String> = cases.iter().map(|&name| name.to_owned()).collect();
    let raw = run_json(&benchmark.display().to_string(), &cli_args, root, root, None)?;
    let list = raw
        .as_array()
        .ok_or_else(|| "metal benchmark did not emit a JSON array".to_owned())?;
    let mut rows = Vec::new();
    for result in list {
        let obj = result
            .as_object()
            .ok_or_else(|| "metal benchmark entry is not a JSON object".to_owned())?;
        let comparisons = obj
            .get("comparisons")
            .and_then(Value::as_array)
            .ok_or_else(|| "metal benchmark entry missing comparisons array".to_owned())?;
        for identity in comparisons {
            let ident = identity
                .as_object()
                .ok_or_else(|| "comparison entry is not a JSON object".to_owned())?;
            let id_ops = ident.get("operations").and_then(Value::as_u64).unwrap_or(0);
            let operations = if id_ops != 0 {
                json!(id_ops)
            } else {
                obj.get("operations").cloned().unwrap_or(Value::Null)
            };
            let output_bytes = match obj.get("output_bytes").and_then(Value::as_u64) {
                Some(0) | None => Value::Null,
                Some(nonzero) => json!(nonzero),
            };
            let mut row = Map::new();
            row.insert("library".to_owned(), obj["library"].clone());
            row.insert("version".to_owned(), obj["version"].clone());
            row.insert("implementation".to_owned(), ident["implementation"].clone());
            row.insert("group".to_owned(), ident["group"].clone());
            row.insert("case".to_owned(), ident["case"].clone());
            row.insert("input".to_owned(), obj["input"].clone());
            row.insert("toolchain".to_owned(), obj["toolchain"].clone());
            row.insert("target".to_owned(), obj["target"].clone());
            row.insert("input_bytes".to_owned(), ident["input_bytes"].clone());
            row.insert("operations".to_owned(), operations);
            row.insert("aggregate".to_owned(), ident["aggregate"].clone());
            row.insert("samples_ns".to_owned(), obj["samples_ns"].clone());
            row.insert("median_ns".to_owned(), obj["median_ns"].clone());
            row.insert("min_ns".to_owned(), obj["min_ns"].clone());
            row.insert("max_ns".to_owned(), obj["max_ns"].clone());
            row.insert(
                "median_absolute_deviation_ns".to_owned(),
                obj["median_absolute_deviation_ns"].clone(),
            );
            row.insert(
                "caller_workspace_bytes".to_owned(),
                obj["caller_workspace_bytes"].clone(),
            );
            row.insert("scratch_bytes".to_owned(), obj["scratch_bytes"].clone());
            row.insert("output_bytes".to_owned(), output_bytes);
            row.insert("observed_checksum".to_owned(), obj["observed_checksum"].clone());
            rows.push(row);
        }
    }
    Ok(rows)
}

fn parse_checksum(value: Option<&Value>) -> Option<u64> {
    match value? {
        Value::Number(num) => num.as_u64(),
        Value::String(text) => text.parse::<u64>().ok(),
        _ => None,
    }
}

fn str_field<'a>(row: &'a Map<String, Value>, key: &str) -> &'a str {
    row.get(key).and_then(Value::as_str).unwrap_or("")
}

fn suite(
    dynamic: bool,
    benchmark: &Path,
    library: &Path,
    workspace: &Path,
    root: &Path,
    toolchain: &str,
) -> Result<Vec<Map<String, Value>>, String> {
    let cases: &[&str] = if dynamic { &DYNAMIC_CASES } else { &[] };
    let mut metal = metal_rows(benchmark, cases, root)?;
    if dynamic {
        metal.retain(|row| is_dynamic_group(str_field(row, "group")));
    }

    let mut aggregates: BTreeMap<(String, String), bool> = BTreeMap::new();
    for row in &metal {
        aggregates.insert(
            (str_field(row, "group").to_owned(), str_field(row, "case").to_owned()),
            row.get("aggregate").and_then(Value::as_bool).unwrap_or(false),
        );
    }

    let mut cargo_args = vec![
        toolchain.to_owned(),
        "run".to_owned(),
        "--release".to_owned(),
        "--quiet".to_owned(),
        "--locked".to_owned(),
        "--manifest-path".to_owned(),
        workspace.join("Cargo.toml").display().to_string(),
    ];
    if dynamic {
        cargo_args.push("--".to_owned());
        cargo_args.push("--dynamic-system-account".to_owned());
    }
    let native_raw = run_json("cargo", &cargo_args, workspace, root, Some(library))?;
    let mut native: Vec<Map<String, Value>> = native_raw
        .as_array()
        .ok_or_else(|| "compare binary did not emit a JSON array".to_owned())?
        .iter()
        .map(|entry| {
            entry
                .as_object()
                .cloned()
                .ok_or_else(|| "compare row is not a JSON object".to_owned())
        })
        .collect::<Result<_, _>>()?;

    if dynamic {
        native.retain(|row| is_dynamic_group(str_field(row, "group")));
    } else {
        let papi_args = vec![workspace.join("papi.mjs").display().to_string()];
        let papi_raw = run_json("node", &papi_args, workspace, root, None)?;
        let papi_list = papi_raw
            .as_array()
            .ok_or_else(|| "papi.mjs did not emit a JSON array".to_owned())?;
        for entry in papi_list {
            native.push(
                entry
                    .as_object()
                    .cloned()
                    .ok_or_else(|| "papi.mjs row is not a JSON object".to_owned())?,
            );
        }
    }

    for row in &mut native {
        let lib = str_field(row, "library").to_owned();
        let group = str_field(row, "group").to_owned();
        let case = str_field(row, "case").to_owned();
        if lib == "Bittensor Core" {
            let mut meta = "captured spec419 Metadata V15; comparator source spec432".to_owned();
            if is_dynamic_group(&group) || group == "account_id" || group == "batches" {
                meta.push_str(
                    "; allocated dynamic values; different work from Metal borrowed results and raw decode/SS58 calls",
                );
            }
            row.insert("metadata".to_owned(), json!(meta));
            let spec_ver = if group == "extrinsics" { 452 } else { 419 };
            row.insert("configured_runtime_spec_version".to_owned(), json!(spec_ver));
            if group == "crypto" {
                match case.as_str() {
                    "sr25519_keypair" => {
                        row.insert(
                            "input".to_owned(),
                            json!("mini secret 0x22 repeated 32 / SDK keypair / public-key endpoint observation"),
                        );
                    }
                    "sr25519_sign" => {
                        row.insert(
                            "input".to_owned(),
                            json!("substrate / message 0x09 repeated 32 / SDK signing without caller-supplied entropy"),
                        );
                    }
                    "sr25519_verify" => {
                        row.insert(
                            "input".to_owned(),
                            json!("substrate / message 0x09 repeated 32 / signature produced once by Core setup signing"),
                        );
                    }
                    _ => {}
                }
            } else if group == "extrinsics" {
                row.insert(
                    "input".to_owned(),
                    json!("V15 metadata419 configured as spec452 / dynamic call composition / SDK sr25519 signing"),
                );
            } else if group == "timelock" {
                row.insert(
                    "input".to_owned(),
                    json!("788 uid/value pairs / round1000 / SDK OsRng / allocated compressed TLE wire"),
                );
            }
        } else if lib == "Subxt" || lib == "@polkadot-api/substrate-bindings" {
            row.insert("metadata".to_owned(), json!("spec499 Metadata V16"));
        }
        if group == "runtime" && case == "open_metadata" {
            if lib == "Subxt" {
                row.insert("input".to_owned(), json!("V16 allocated metadata object decode"));
            } else if lib == "@polkadot-api/substrate-bindings" {
                row.insert(
                    "input".to_owned(),
                    json!("V16 metadata decode, unification, lookup and dynamic builder"),
                );
            }
        }
        row.insert("implementation".to_owned(), Value::Null);
        let agg = aggregates.get(&(group, case)).copied().unwrap_or(false);
        row.insert("aggregate".to_owned(), json!(agg));
    }

    let mut combined = metal;
    combined.extend(native);

    let mut checksums: BTreeMap<(String, String), u64> = BTreeMap::new();
    for row in &combined {
        let group = str_field(row, "group");
        let case = str_field(row, "case");
        let checked = is_dynamic_group(group)
            || matches!(
                group,
                "calls"
                    | "storage_dynamic"
                    | "event_dynamic"
                    | "runtime_api"
                    | "scale"
                    | "account_id"
                    | "batches"
            )
            || (group == "evm" && case == "eip1559_signed");
        if checked {
            let observed = parse_checksum(row.get("observed_checksum"))
                .ok_or_else(|| format!("{group}.{case} missing integer observed_checksum"))?;
            let key_group = if is_dynamic_group(group) {
                "storage_dynamic".to_owned()
            } else {
                group.to_owned()
            };
            let key = (key_group, case.to_owned());
            if let Some(&previous) = checksums.get(&key) {
                if previous != observed {
                    return Err(format!(
                        "{case} implementations observed different outputs ({previous} != {observed})"
                    ));
                }
            } else {
                checksums.insert(key, observed);
            }
        }
    }

    Ok(combined)
}

type RowKey = (String, String, Option<String>, String, String);

fn row_key(row: &Map<String, Value>) -> RowKey {
    (
        str_field(row, "library").to_owned(),
        str_field(row, "version").to_owned(),
        row.get("implementation")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned),
        str_field(row, "group").to_owned(),
        str_field(row, "case").to_owned(),
    )
}

fn median_u64(values: &[u64]) -> u64 {
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let len = sorted.len();
    if len == 0 {
        return 0;
    }
    if len % 2 == 1 {
        sorted[len / 2]
    } else {
        let low = u128::from(sorted[len / 2 - 1]);
        let high = u128::from(sorted[len / 2]);
        ((low + high) / 2) as u64
    }
}

fn combine(suites: &[Vec<Map<String, Value>>]) -> Result<Vec<Map<String, Value>>, String> {
    let first_suite = suites
        .first()
        .ok_or_else(|| "cannot combine zero suites".to_owned())?;
    let expected: BTreeSet<RowKey> = first_suite.iter().map(row_key).collect();
    for (idx, rows) in suites.iter().enumerate().skip(1) {
        let keys: BTreeSet<RowKey> = rows.iter().map(row_key).collect();
        if keys != expected {
            return Err(format!("comparison suite {} produced a different case set", idx + 1));
        }
    }

    let mut combined = Vec::with_capacity(first_suite.len());
    for first in first_suite {
        let key = row_key(first);
        let matching: Vec<&Map<String, Value>> = suites
            .iter()
            .flat_map(|rows| rows.iter())
            .filter(|row| row_key(row) == key)
            .collect();

        let mut row = first.clone();
        let mut suite_medians = Vec::with_capacity(matching.len());
        let mut samples_matrix: Vec<Value> = Vec::with_capacity(matching.len());
        let mut flattened: Vec<u64> = Vec::new();
        for item in &matching {
            suite_medians.push(item["median_ns"].as_u64().unwrap_or(0));
            let sample_list = item["samples_ns"]
                .as_array()
                .ok_or_else(|| format!("missing samples_ns for {key:?}"))?;
            for value in sample_list {
                flattened.push(value.as_u64().unwrap_or(0));
            }
            samples_matrix.push(Value::Array(sample_list.clone()));
        }
        let median_ns = median_u64(&suite_medians);
        let min_ns = flattened.iter().copied().min().unwrap_or(0);
        let max_ns = flattened.iter().copied().max().unwrap_or(0);
        let deviations: Vec<u64> = flattened.iter().map(|&s| s.abs_diff(median_ns)).collect();
        let mad = median_u64(&deviations);

        row.insert("samples_ns".to_owned(), Value::Array(samples_matrix));
        row.insert("suite_medians_ns".to_owned(), json!(suite_medians));
        row.insert("median_ns".to_owned(), json!(median_ns));
        row.insert("min_ns".to_owned(), json!(min_ns));
        row.insert("max_ns".to_owned(), json!(max_ns));
        row.insert("median_absolute_deviation_ns".to_owned(), json!(mad));

        for field in ["allocator_calls", "allocated_bytes"] {
            let values: Vec<u64> = matching
                .iter()
                .filter_map(|item| item.get(field).and_then(Value::as_u64))
                .collect();
            if !values.is_empty() {
                row.insert(field.to_owned(), json!(median_u64(&values)));
            }
        }

        let checksums: BTreeSet<u64> = matching
            .iter()
            .filter_map(|item| parse_checksum(item.get("observed_checksum")))
            .collect();
        if checksums.len() > 1 {
            return Err(format!("comparison suites produced different outputs for {key:?}"));
        }

        combined.push(row);
    }
    Ok(combined)
}

fn json_report(
    rows: &[Map<String, Value>],
    dynamic: bool,
    suite_count: usize,
    benchmark: &Path,
    library: &Path,
    source: &Path,
    manifest: &Path,
    root: &Path,
    rust_build: &Value,
    toolchain: &str,
) -> Result<Value, String> {
    let mut tools = Map::new();
    tools.insert("rustc".to_owned(), json!(tool_version("rustc", &[toolchain, "--version"])?));
    tools.insert("cargo".to_owned(), json!(tool_version("cargo", &[toolchain, "--version"])?));
    if !dynamic {
        tools.insert("node".to_owned(), json!(tool_version("node", &["--version"])?));
        tools.insert(
            "v8".to_owned(),
            json!(tool_version("node", &["-p", "process.versions.v8"])?),
        );
        tools.insert("pnpm".to_owned(), json!(tool_version("pnpm", &["--version"])?));
    }

    let mut rust_cfg = Map::new();
    rust_cfg.insert("profile".to_owned(), json!("release"));
    rust_cfg.insert("opt_level".to_owned(), json!(3));
    rust_cfg.insert("lto".to_owned(), json!("fat"));
    rust_cfg.insert("codegen_units".to_owned(), json!(1));
    rust_cfg.insert("panic".to_owned(), json!("abort"));
    rust_cfg.insert("overflow_checks".to_owned(), json!(false));
    rust_cfg.insert(
        "cpu".to_owned(),
        json!("compiler default unless overridden by rustflags"),
    );
    if let Some(extra) = rust_build.as_object() {
        for (key, value) in extra {
            rust_cfg.insert(key.clone(), value.clone());
        }
    }

    let node_cfg = if dynamic {
        Value::Null
    } else {
        json!({
            "jit": "default",
            "preparation": "one untimed complete correctness call",
            "command": "node tests/bench/compare/papi.mjs",
        })
    };

    let logical_cpus = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let mut artifact = file_record(library)?;
    if let Some(obj) = artifact.as_object_mut() {
        obj.insert("name".to_owned(), json!("libbittensor_metal.a"));
    }

    Ok(json!({
        "schema": 4,
        "host": {
            "platform": host_platform(),
            "machine": env::consts::ARCH,
            "cpu": cpu_model(),
            "logical_cpus": logical_cpus,
            "cpu_affinity": "not controlled by the benchmark harness",
            "frequency": "not controlled by the benchmark harness",
        },
        "tools": tools,
        "metal_artifact": artifact,
        "metal_benchmark": file_record(benchmark)?,
        "metal_source": file_record(source)?,
        "inputs": {
            "header": file_record(&root.join("include/bittensor_metal.h"))?,
            "metadata": file_record(&root.join("metadata/subtensor.scale"))?,
            "core_metadata": file_record(&root.join("tests/vectors/subtensor_spec_419_v15.scale"))?,
            "manifest": file_record(manifest)?,
        },
        "configuration": {
            "metal": {
                "profile": "release",
                "command": "tools/verify.sh bench-compare",
                "compilation": "Native Rust benchmark rows call the workspace crates directly; foreign Metal FFI rows link the recorded static archive built from link_root.",
            },
            "rust": rust_cfg,
            "node": node_cfg,
            "allocation_measurement": "Rust rows count calls through Rust's global allocator; foreign-code and libc allocation are outside that counter. Node rows have no allocation measurement.",
            "memory_extents": "Workspace and scratch fields record supplied capacities, not complete prepared context, process memory or stack. Unreported extents are null.",
            "calls": "Comparable add_stake rows use the captured b220\u{2026}4ff80c hotkey and the same varying netuid/amount values. Their timed byte observation is encoded length plus first and last byte; setup checks the complete captured call. Metal/Subxt generated arguments, Core SS58/dynamic metadata preparation, and PAPI SS58 codecs perform different work.",
            "dynamic_values": "System.Account rows consume all eight numeric leaves and compare observations. Core uses allocated V15 batch values; Subxt uses V16 recursive values; PAPI uses V16 JavaScript values; Metal uses V16 caller-owned nodes or a cursor. Dynamic Active and Balances rows validate complete values; generated Metal rows use fixed typed values. Representation, metadata resolution and allocation work differ. Metadata-open measures workspace sizing+initialization in Metal, an allocated metadata object in Subxt, and metadata/unification/lookup/builder in PAPI. These rows establish no equal-work speed ratio or cross-runtime conformance.",
            "suite_count": suite_count,
            "samples_per_suite": SAMPLES_PER_SUITE,
        },
        "rows": rows,
    }))
}

fn format_duration(ns: f64) -> String {
    if ns < 1_000.0 {
        format!("{ns:.3} ns")
    } else if ns < 1_000_000.0 {
        format!("{:.3} us", ns / 1_000.0)
    } else {
        format!("{:.3} ms", ns / 1_000_000.0)
    }
}

fn library_label(row: &Map<String, Value>) -> String {
    let mut label = format!("{} {}", str_field(row, "library"), str_field(row, "version"));
    if let Some(implementation) = row.get("implementation").and_then(Value::as_str) {
        label.push(' ');
        label.push_str(implementation);
    }
    label
}

fn print_table(rows: &[Map<String, Value>], cases: &[(&str, &str, &str)], libraries: &[&str]) {
    println!("| Operation | {} |", libraries.join(" | "));
    let sep: Vec<&str> = libraries.iter().map(|_| "---:").collect();
    println!("|---|{}|", sep.join("|"));
    for &(label, group, case) in cases {
        let mut cells = Vec::with_capacity(libraries.len());
        for &library in libraries {
            let matched = rows.iter().find(|row| {
                library_label(row) == library
                    && str_field(row, "group") == group
                    && str_field(row, "case") == case
            });
            match matched {
                None => cells.push("\u{2014}".to_owned()),
                Some(row) => {
                    let median = row["median_ns"].as_u64().unwrap_or(0) as f64;
                    if row.get("aggregate").and_then(Value::as_bool).unwrap_or(false) {
                        cells.push(format_duration(median));
                    } else {
                        let ops = row["operations"].as_u64().unwrap_or(1).max(1) as f64;
                        cells.push(format_duration(median / ops));
                    }
                }
            }
        }
        println!("| {label} | {} |", cells.join(" | "));
    }
}

fn print_throughput_table(
    rows: &[Map<String, Value>],
    cases: &[(&str, &str, &str)],
    libraries: &[&str],
) {
    println!("| Payload | {} |", libraries.join(" | "));
    let sep: Vec<&str> = libraries.iter().map(|_| "---:").collect();
    println!("|---|{}|", sep.join("|"));
    for &(label, group, case) in cases {
        let mut cells = Vec::with_capacity(libraries.len());
        for &library in libraries {
            let matched = rows.iter().find(|row| {
                library_label(row) == library
                    && str_field(row, "group") == group
                    && str_field(row, "case") == case
            });
            match matched.and_then(|row| {
                row.get("input_bytes")
                    .and_then(Value::as_u64)
                    .map(|bytes| (row, bytes))
            }) {
                None => cells.push("\u{2014}".to_owned()),
                Some((row, input_bytes)) => {
                    let median = row["median_ns"].as_u64().unwrap_or(0) as f64;
                    let ops = row["operations"].as_u64().unwrap_or(1).max(1) as f64;
                    let ns_per_op = median / ops;
                    cells.push(format!("{:.1} MB/s", (input_bytes as f64) * 1_000.0 / ns_per_op));
                }
            }
        }
        println!("| {label} | {} |", cells.join(" | "));
    }
}

fn print_markdown(rows: &[Map<String, Value>], dynamic: bool) {
    println!(
        "Core uses captured spec419 V15 metadata and spec432 source; Metal, Subxt and PAPI use spec499 V16 metadata. Core allocates dynamic values; Metal dynamic cursors, generated typed decoders and raw decode/SS58 calls perform different work. Metadata-open also measures different preparation. Crypto sign/verify use Metal message0x42/fixed entropy versus Core message0x09/SDK signing; keypair returned-state observations differ. Extrinsic signing and timelock encryption use different entropy and preparation. These rows claim no equal-work speed ratio."
    );
    if dynamic {
        print_table(
            rows,
            &[
                ("Raw public APIs x100", "storage_dynamic_raw", "system_account_100"),
                ("Raw public APIs x1,000", "storage_dynamic_raw", "system_account_1000"),
                ("Same task x100", "storage_dynamic_same_task", "system_account_100"),
                ("Same task x1,000", "storage_dynamic_same_task", "system_account_1000"),
                ("Observation control x100", "storage_dynamic_control", "system_account_100"),
                ("Observation control x1,000", "storage_dynamic_control", "system_account_1000"),
            ],
            &["Bittensor Metal 0.1.0", "Bittensor Core 0.1.0"],
        );
        return;
    }

    let four_libs = [
        "Bittensor Metal 0.1.0",
        "Bittensor Core 0.1.0",
        "Subxt 0.50.2",
        "@polkadot-api/substrate-bindings 0.20.3",
    ];
    print_table(
        rows,
        &[
            ("Open FINNEY metadata", "runtime", "open_metadata"),
            ("Encode add_stake x1,000", "calls", "add_stake_1000"),
            ("Encode set_weights", "calls", "set_weights"),
            ("Sign add_stake extrinsic", "extrinsics", "add_stake_signed"),
            ("Build System.Account key x1,000", "storage_key", "system_account_1000"),
            ("Decode System.Account x100", "storage", "system_account_100"),
            ("Decode System.Account x1,000", "storage", "system_account_1000"),
            ("Decode Active x1,000", "storage", "active_1000"),
            ("Decode Balances event x1,000", "event", "balances_1000"),
            ("Encode/decode account_nonce x1,000", "runtime_api", "account_nonce_1000"),
            ("sr25519 sign", "crypto", "sr25519_sign"),
            ("sr25519 verify", "crypto", "sr25519_verify"),
            ("Timelock 788 weight pairs", "timelock", "weights_788"),
            ("Shield signed extrinsic", "shield", "signed_extrinsic"),
        ],
        &four_libs,
    );
    println!();
    print_table(
        rows,
        &[
            ("Dynamic System.Account x100, full leaf observation", "storage_dynamic_raw", "system_account_100"),
            ("Dynamic System.Account x1,000, full leaf observation", "storage_dynamic_raw", "system_account_1000"),
            ("Dynamic Active x1,000, full value check", "storage_dynamic", "active_1000"),
            ("Dynamic Balances event x1,000, full value check", "event_dynamic", "balances_1000"),
        ],
        &four_libs,
    );
    println!();
    print_table(
        rows,
        &[
            ("Keypair from mini secret", "crypto", "sr25519_keypair"),
            ("Hard derivation", "crypto", "sr25519_derive_hard"),
            ("Soft derivation", "crypto", "sr25519_derive_soft"),
            ("Sign", "crypto", "sr25519_sign"),
            ("Verify", "crypto", "sr25519_verify"),
        ],
        &["Bittensor Metal 0.1.0", "Bittensor Core 0.1.0"],
    );
    println!();
    print_table(
        rows,
        &[
            ("Workspace sizing", "runtime", "workspace_size"),
            ("Initialize with known workspace", "runtime", "init_known_workspace"),
            ("First open including sizing", "runtime", "open_metadata"),
        ],
        &four_libs,
    );
    println!();
    print_table(
        rows,
        &[("Encode add_stake dynamically", "calls", "add_stake_dynamic")],
        &["Bittensor Metal 0.1.0", "Subxt 0.50.2"],
    );
    println!();
    print_table(
        rows,
        &[
            ("Read storage + verify proof", "storage", "read_and_verify_proof"),
            ("Dynamic System.Account x1,000", "storage", "system_account_dynamic_1000"),
            ("Generated AccountNonce API x1,000", "runtime_api", "account_nonce_1000"),
            ("Push encoded value", "metadata", "push_encoded"),
            ("Timelock 788 weight pairs", "timelock", "weights_788"),
            ("Shield signed extrinsic", "shield", "signed_extrinsic"),
        ],
        &["Bittensor Metal 0.1.0"],
    );
    println!();
    print_table(
        rows,
        &[("Sign EIP-1559 transaction", "evm", "eip1559_signed")],
        &["Bittensor Metal 0.1.0", "Alloy 2.1.1"],
    );
    println!();
    let scale_libs = [
        "Bittensor Metal 0.1.0",
        "Bittensor Metal 0.1.0 Rust",
        "@polkadot-api/substrate-bindings 0.20.3",
        "parity-scale-codec 3.7.5",
    ];
    print_table(
        rows,
        &[
            ("u32", "scale", "u32_roundtrip"),
            ("u64", "scale", "u64_roundtrip"),
            ("Compact u32", "scale", "compact_u32_roundtrip"),
            ("H256", "scale", "h256_roundtrip"),
            ("AccountId32", "scale", "account_id32_roundtrip"),
            ("String, 9 bytes", "scale", "string_roundtrip"),
            ("(u32, u64, bool)", "scale", "tuple_roundtrip"),
            ("Vec<u32>, 64 items", "scale", "vec_u32_64_roundtrip"),
            ("Vec<u32>, 1,024 items", "scale", "vec_u32_1024_roundtrip"),
            ("Vec<u32>, 16,384 items", "scale", "vec_u32_16384_roundtrip"),
        ],
        &scale_libs,
    );
    println!();
    print_throughput_table(
        rows,
        &[
            ("Vec<u32>, 64 items", "scale", "vec_u32_64_roundtrip"),
            ("Vec<u32>, 1,024 items", "scale", "vec_u32_1024_roundtrip"),
            ("Vec<u32>, 16,384 items", "scale", "vec_u32_16384_roundtrip"),
        ],
        &scale_libs,
    );
    println!();
    print_table(
        rows,
        &[
            ("Decode AccountId32", "account_id", "decode_raw"),
            ("Decode + SS58", "account_id", "decode_ss58"),
        ],
        &[
            "Bittensor Metal 0.1.0",
            "Bittensor Core 0.1.0",
            "Subxt 0.50.2",
            "@polkadot-api/substrate-bindings 0.20.3",
            "parity-scale-codec 3.7.5",
        ],
    );
    println!();
    print_table(
        rows,
        &[
            ("AccountId32 x10", "batches", "account_id32_10"),
            ("AccountId32 x100", "batches", "account_id32_100"),
            ("AccountId32 x1,000", "batches", "account_id32_1000"),
            ("Mixed x100", "batches", "mixed_100"),
        ],
        &[
            "Bittensor Metal 0.1.0",
            "Bittensor Core 0.1.0",
            "@polkadot-api/substrate-bindings 0.20.3",
        ],
    );
}

fn stage_workspace(root: &Path) -> Result<StagedWorkspace, String> {
    let toolchain = read_toolchain_arg(root)?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let temp_root = env::temp_dir().join(format!(
        "metal-bench-compare-{}-{stamp}",
        std::process::id()
    ));
    let workspace = temp_root.join("tests/bench/compare");
    let source_dir = root.join("tests/bench/compare");
    for name in STAGED_FILES {
        let dest = workspace.join(name);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)
                .map_err(|err| format!("cannot create {}: {err}", parent.display()))?;
        }
        fs::copy(source_dir.join(name), &dest)
            .map_err(|err| format!("cannot copy {name}: {err}"))?;
    }
    fs::copy(root.join("rust-toolchain.toml"), temp_root.join("rust-toolchain.toml"))
        .map_err(|err| format!("cannot copy rust-toolchain.toml: {err}"))?;
    let metadata_dest = temp_root.join("metadata/subtensor.scale");
    if let Some(parent) = metadata_dest.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("cannot create {}: {err}", parent.display()))?;
    }
    fs::copy(root.join("metadata/subtensor.scale"), &metadata_dest)
        .map_err(|err| format!("cannot copy metadata/subtensor.scale: {err}"))?;
    Ok(StagedWorkspace { temp_root, workspace, toolchain })
}

fn run(args: Args) -> Result<(), String> {
    let root = locate_root(args.root)?;
    let benchmark = fs::canonicalize(&args.metal_bench)
        .map_err(|err| format!("cannot resolve {}: {err}", args.metal_bench.display()))?;
    let library = fs::canonicalize(&args.metal_library)
        .map_err(|err| format!("cannot resolve {}: {err}", args.metal_library.display()))?;
    let source = fs::canonicalize(&args.metal_source)
        .map_err(|err| format!("cannot resolve {}: {err}", args.metal_source.display()))?;
    let manifest = fs::canonicalize(&args.metal_manifest)
        .map_err(|err| format!("cannot resolve {}: {err}", args.metal_manifest.display()))?;

    let staged = stage_workspace(&root)?;
    let toolchain = staged.toolchain.clone();
    let manifest_arg = staged.workspace.join("Cargo.toml").display().to_string();

    let rust_build = if args.json {
        run_json(
            "cargo",
            &[
                toolchain.clone(),
                "run".to_owned(),
                "--release".to_owned(),
                "--quiet".to_owned(),
                "--locked".to_owned(),
                "--manifest-path".to_owned(),
                manifest_arg,
                "--".to_owned(),
                "--build-identity".to_owned(),
            ],
            &staged.workspace,
            &root,
            Some(&library),
        )?
    } else {
        Value::Null
    };

    if !args.dynamic_system_account {
        let status = Command::new("pnpm")
            .args(["install", "--frozen-lockfile"])
            .current_dir(&staged.workspace)
            .stdout(Stdio::null())
            .status()
            .map_err(|err| format!("failed to run pnpm install: {err}"))?;
        if !status.success() {
            return Err(format!("pnpm install exited with status {status}"));
        }
    }

    let mut suites = Vec::with_capacity(args.suites);
    for _ in 0..args.suites {
        suites.push(suite(
            args.dynamic_system_account,
            &benchmark,
            &library,
            &staged.workspace,
            &root,
            &toolchain,
        )?);
    }
    let rows = combine(&suites)?;
    drop(staged);

    if args.json {
        let report = json_report(
            &rows,
            args.dynamic_system_account,
            args.suites,
            &benchmark,
            &library,
            &source,
            &manifest,
            &root,
            &rust_build,
            &toolchain,
        )?;
        let text = serde_json::to_string_pretty(&report)
            .map_err(|err| format!("cannot serialize report JSON: {err}"))?;
        println!("{text}");
    } else {
        print_markdown(&rows, args.dynamic_system_account);
    }
    Ok(())
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(args) => args,
        Err(message) => {
            let _ = io::Write::write_fmt(&mut io::stderr(), format_args!("bench-compare-runner: {message}\n"));
            return ExitCode::from(2);
        }
    };
    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            let _ = io::Write::write_fmt(&mut io::stderr(), format_args!("bench-compare-runner: {message}\n"));
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn median_handles_odd_and_even_slices() {
        assert_eq!(median_u64(&[30, 10, 20]), 20);
        assert_eq!(median_u64(&[40, 10, 30, 20]), 25);
        assert_eq!(median_u64(&[]), 0);
    }

    #[test]
    fn format_duration_picks_ns_us_or_ms() {
        assert_eq!(format_duration(42.5), "42.500 ns");
        assert_eq!(format_duration(12_500.0), "12.500 us");
        assert_eq!(format_duration(2_500_000.0), "2.500 ms");
    }

    #[test]
    fn parse_toolchain_channel_reads_pinned_channel() {
        let toml = "[toolchain]\nchannel = \"1.100.0\"\ncomponents = [\"clippy\"]\n";
        assert_eq!(parse_toolchain_channel(toml).unwrap(), "1.100.0");
        assert!(parse_toolchain_channel("[toolchain]\n").is_err());
    }

    #[test]
    fn combine_aggregates_suite_medians_bounds_and_mad() {
        let make_row = |median: u64, samples: &[u64]| -> Map<String, Value> {
            json!({
                "library": "Bittensor Metal",
                "version": "0.1.0",
                "implementation": null,
                "group": "scale",
                "case": "u32_roundtrip",
                "median_ns": median,
                "samples_ns": samples,
                "observed_checksum": 7,
            })
            .as_object()
            .unwrap()
            .clone()
        };
        let s1 = vec![make_row(100, &[90, 100, 110])];
        let s2 = vec![make_row(120, &[110, 120, 130])];
        let s3 = vec![make_row(140, &[130, 140, 150])];
        let combined = combine(&[s1, s2, s3]).unwrap();
        assert_eq!(combined.len(), 1);
        assert_eq!(combined[0]["median_ns"], json!(120));
        assert_eq!(combined[0]["min_ns"], json!(90));
        assert_eq!(combined[0]["max_ns"], json!(150));
        assert_eq!(combined[0]["suite_medians_ns"], json!([100, 120, 140]));
    }
}
