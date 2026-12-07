//! Cortex-M33 ELF indexing and instruction/stack budget verification.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, Read as _, Write as _};
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::{ArgumentsError, Location, Process, RunError, path, text};

/// Prefix of every C interface export recorded in transcripts.
const EXPORT_PREFIX: &str = "bittensor_metal_";

/// Name of the lower-bound symbol of the Cortex-M33 stack.
const STACK_LOW_SYMBOL: &str = "__stack_limit";

/// Name of the upper-bound symbol of the Cortex-M33 stack.
const STACK_TOP_SYMBOL: &str = "__stack_top";

/// Name of the generated symbol range index file.
const SYMBOLS_FILE_NAME: &str = "symbols.tsv";

/// Name of the generated callsite relocation index file.
const CALLSITES_FILE_NAME: &str = "callsites.tsv";

/// Suffix naming a retained program whose per-call instruction counts are bounded.
const RETAINED_SUFFIX: &str = "/retained";

/// Header line of a serialized budget table.
const BUDGET_HEADER: &str = "program\tkind\tindex\toperation\tinstructions\tpeak_stack";

/// Kind field of a program total row in a budget table.
const KIND_TOTAL: &str = "total";

/// Kind field of a call row in a budget table.
const KIND_CALL: &str = "call";

/// Operation placeholder in a total row of a budget table.
const TOTAL_OPERATION: &str = "-";

/// Minimum whitespace-separated columns in a `readelf --wide --symbols` row.
const MIN_SYMBOL_FIELDS: usize = 8;

/// Minimum whitespace-separated columns in a `readelf --wide --relocs` row.
const MIN_CALLSITE_FIELDS: usize = 5;

/// Tab-separated columns in a transcript `call` row.
const CALL_ROW_FIELDS: usize = 3;

/// Tab-separated columns in a transcript `return` row.
const RETURN_ROW_FIELDS: usize = 4;

/// Tab-separated columns in a serialized budget TSV row.
const BUDGET_ROW_FIELDS: usize = 6;

/// Most bytes read from `readelf` output, exclusive.
const MAX_READELF_BYTES: u64 = 1 << 28;

/// Most bytes read from a transcript or budget file, exclusive.
const MAX_BUDGET_FILE_BYTES: u64 = 1 << 28;

/// Most function symbols indexed from one ELF image.
const MAX_SYMBOLS: usize = 1 << 20;

/// Most callsite relocations indexed from one ELF image.
const MAX_CALLSITES: usize = 1 << 20;

/// Most programs compared or summarized in one budget table.
const MAX_PROGRAMS: usize = 64;

/// Most returned calls recorded for one program.
const MAX_PROGRAM_CALLS: usize = 1 << 20;

/// Arguments of `measure index-elf`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct IndexArguments<'raw> {
    /// The ELF image to inspect.
    pub elf: &'raw Path,
    /// The directory where `symbols.tsv` and `callsites.tsv` are written.
    pub output_directory: &'raw Path,
    /// The `readelf` executable, a path or a name in `PATH`.
    pub readelf: &'raw OsStr,
}

/// Optional slots parsed for `measure index-elf`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct IndexOptions<'raw> {
    /// Value of `--elf`.
    elf: Option<&'raw OsStr>,
    /// Value of `--out-dir`.
    output_directory: Option<&'raw OsStr>,
    /// Value of `--readelf`.
    readelf: Option<&'raw OsStr>,
}

impl<'raw> IndexOptions<'raw> {
    /// No option given.
    const EMPTY: Self = Self { elf: None, output_directory: None, readelf: None };

    /// Slot for `name`, or `None` for an unknown option.
    const fn slot(&mut self, name: &[u8]) -> Option<&mut Option<&'raw OsStr>> {
        match name {
            b"--elf" => Some(&mut self.elf),
            b"--out-dir" => Some(&mut self.output_directory),
            b"--readelf" => Some(&mut self.readelf),
            _ => None,
        }
    }
}

impl<'raw> IndexArguments<'raw> {
    /// Parses the arguments that follow `index-elf`.
    pub(crate) fn parse(raw: &'raw [OsString]) -> Result<Self, ArgumentsError> {
        let mut options = IndexOptions::EMPTY;
        let mut arguments = (2..).zip(raw);
        // Bound: each pass consumes one or two arguments from `raw`.
        while let Some((position, argument)) = arguments.next() {
            let split = split_option(position, argument)?;
            let Some(slot) = split.name.and_then(|option_name| options.slot(option_name)) else {
                return Err(ArgumentsError::UnknownOption { position });
            };
            if slot.is_some() {
                return Err(ArgumentsError::DuplicateOption { position });
            }
            let value = next_option_value(split.inline, &mut arguments)
                .ok_or(ArgumentsError::MissingValue { position })?;
            *slot = Some(value);
        }
        Ok(Self {
            elf: crate::required(options.elf, "--elf")?,
            output_directory: crate::required(options.output_directory, "--out-dir")?,
            readelf: options.readelf.ok_or(ArgumentsError::MissingOption { name: "--readelf" })?,
        })
    }
}

/// Arguments of `measure summarize-budget`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SummarizeArguments<'raw> {
    /// Program keys mapped to their raw transcript file paths.
    pub entries: BTreeMap<String, &'raw Path>,
}

impl<'raw> SummarizeArguments<'raw> {
    /// Parses the arguments that follow `summarize-budget`.
    pub(crate) fn parse(raw: &'raw [OsString]) -> Result<Self, ArgumentsError> {
        let mut entries: BTreeMap<String, &'raw Path> = BTreeMap::new();
        let mut arguments = (2..).zip(raw);
        // Bound: each pass consumes one or two arguments from `raw`.
        while let Some((position, argument)) = arguments.next() {
            let split = split_option(position, argument)?;
            if split.name != Some(b"--entry") {
                return Err(ArgumentsError::UnknownOption { position });
            }
            let value = next_option_value(split.inline, &mut arguments)
                .ok_or(ArgumentsError::MissingValue { position })?;
            let (program, transcript_path) = parse_entry_value(position, value)?;
            if entries.len() >= MAX_PROGRAMS {
                return Err(ArgumentsError::InvalidEntry { position });
            }
            if entries.contains_key(&program) {
                return Err(ArgumentsError::DuplicateOption { position });
            }
            let _: Option<&'raw Path> = entries.insert(program, transcript_path);
        }
        if entries.is_empty() {
            return Err(ArgumentsError::MissingOption { name: "--entry" });
        }
        Ok(Self { entries })
    }
}

/// Arguments of `measure check-budget`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CheckArguments<'raw> {
    /// Recorded baseline TSV path.
    pub baseline: &'raw Path,
    /// Newly measured candidate TSV path.
    pub candidate: &'raw Path,
}

/// Optional slots parsed for `measure check-budget`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CheckOptions<'raw> {
    /// Value of `--baseline`.
    baseline: Option<&'raw OsStr>,
    /// Value of `--candidate`.
    candidate: Option<&'raw OsStr>,
}

impl<'raw> CheckOptions<'raw> {
    /// No option given.
    const EMPTY: Self = Self { baseline: None, candidate: None };

    /// Slot for `name`, or `None` for an unknown option.
    const fn slot(&mut self, name: &[u8]) -> Option<&mut Option<&'raw OsStr>> {
        match name {
            b"--baseline" => Some(&mut self.baseline),
            b"--candidate" => Some(&mut self.candidate),
            _ => None,
        }
    }
}

impl<'raw> CheckArguments<'raw> {
    /// Parses the arguments that follow `check-budget`.
    pub(crate) fn parse(raw: &'raw [OsString]) -> Result<Self, ArgumentsError> {
        let mut options = CheckOptions::EMPTY;
        let mut arguments = (2..).zip(raw);
        // Bound: each pass consumes one or two arguments from `raw`.
        while let Some((position, argument)) = arguments.next() {
            let split = split_option(position, argument)?;
            let Some(slot) = split.name.and_then(|option_name| options.slot(option_name)) else {
                return Err(ArgumentsError::UnknownOption { position });
            };
            if slot.is_some() {
                return Err(ArgumentsError::DuplicateOption { position });
            }
            let value = next_option_value(split.inline, &mut arguments)
                .ok_or(ArgumentsError::MissingValue { position })?;
            *slot = Some(value);
        }
        Ok(Self {
            baseline: crate::required(options.baseline, "--baseline")?,
            candidate: crate::required(options.candidate, "--candidate")?,
        })
    }
}

/// One option argument split into its name and optional inline value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SplitOption<'raw> {
    /// Value following `=`, when present.
    pub inline: Option<&'raw [u8]>,
    /// Option name before `=`, or the whole argument.
    pub name: Option<&'raw [u8]>,
}

/// One symbol span extracted from `readelf --wide --symbols`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct SymbolSpan {
    /// End address, exclusive.
    end: u32,
    /// Function symbol name.
    name: String,
    /// Start address, inclusive.
    start: u32,
}

/// Mutable state accumulated while scanning `readelf` output.
struct ListingAccumulator {
    /// Callsite addresses mapped to exported target names.
    callsites: BTreeMap<u32, String>,
    /// Function spans starting at each address.
    entries: BTreeMap<u32, Vec<SymbolSpan>>,
    /// Function spans ending at each address.
    exits: BTreeMap<u32, Vec<SymbolSpan>>,
    /// Address of `__stack_limit`.
    stack_low: Option<u32>,
    /// Address of `__stack_top`.
    stack_top: Option<u32>,
    /// Number of function symbols recorded so far.
    symbol_count: usize,
}

impl ListingAccumulator {
    /// Empty accumulator.
    const EMPTY: Self = Self {
        callsites: BTreeMap::new(),
        entries: BTreeMap::new(),
        exits: BTreeMap::new(),
        stack_low: None,
        stack_top: None,
        symbol_count: 0,
    };
}

/// One non-overlapping address range in `symbols.tsv`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SymbolRange {
    /// End address, exclusive.
    end: u32,
    /// Whether `start` is an entry point of an exported function.
    exported: bool,
    /// Sorted unique names active on this range.
    names: Vec<String>,
    /// Start address, inclusive.
    start: u32,
}

/// Indexed symbols, callsite relocations and stack bounds extracted from an ELF image.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ElfIndex {
    /// Callsite address mapped to exported target symbol name.
    callsites: BTreeMap<u32, String>,
    /// Ordered non-overlapping function ranges.
    ranges: Vec<SymbolRange>,
    /// Address of `__stack_limit`.
    stack_low: u32,
    /// Address of `__stack_top`.
    stack_top: u32,
}

/// Measurements of one returned C API call.
#[derive(Debug, Clone, PartialEq, Eq)]
struct CallMetric {
    /// Retired instructions during the call.
    instructions: u64,
    /// Exported C API function name.
    operation: String,
    /// Peak stack usage in bytes during the call.
    peak_stack: u32,
}

/// Parsed measurements of one program run.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ProgramBudget {
    /// Returned calls in return order.
    calls: Vec<CallMetric>,
    /// Total retired instructions of the whole program.
    total_instructions: u64,
}

/// Measurements of every program in a budget table, ordered by program key.
type BudgetTable = BTreeMap<String, ProgramBudget>;

/// Result of comparing a candidate budget against a recorded baseline.
#[derive(Debug, Clone, PartialEq, Eq)]
struct BudgetComparison {
    /// Number of programs present in both baseline and candidate.
    compared: usize,
    /// Diagnostic lines for every excess or structural mismatch.
    excesses: Vec<String>,
}

/// Runs `measure index-elf`.
pub(crate) fn run_index_elf<W: std::io::Write>(
    arguments: &IndexArguments<'_>,
    process: &Process<'_>,
    output: &mut W,
) -> Result<(), RunError> {
    let readelf_path = path::which(arguments.readelf, process.search_path, process.root)
        .ok_or(RunError::ReadelfNotFound)?;
    let readelf = resolve(&process.root.join(readelf_path), Location::Readelf)?;
    let elf = resolve(&process.root.join(arguments.elf), Location::ElfImage)?;
    let output_directory = process.root.join(arguments.output_directory);
    fs::create_dir_all(&output_directory)
        .map_err(|source| RunError::Create { location: Location::OutputDirectory, source })?;
    let listing = run_readelf(&readelf, &elf)?;
    let index = parse_elf_listing(&listing)?;
    write_symbols_file(&output_directory.join(SYMBOLS_FILE_NAME), &index.ranges)?;
    write_callsites_file(&output_directory.join(CALLSITES_FILE_NAME), &index.callsites)?;
    writeln!(output, "{:x} {:x}", index.stack_low, index.stack_top).map_err(RunError::Output)?;
    output.flush().map_err(RunError::Output)
}

/// Runs `measure summarize-budget`.
pub(crate) fn run_summarize<W: std::io::Write>(
    arguments: &SummarizeArguments<'_>,
    process: &Process<'_>,
    output: &mut W,
) -> Result<(), RunError> {
    let mut table: BudgetTable = BTreeMap::new();
    for (program, transcript_path) in &arguments.entries {
        let resolved = resolve(&process.root.join(transcript_path), Location::Transcript)?;
        let content = read_bounded_file(&resolved, Location::Transcript, MAX_BUDGET_FILE_BYTES)?;
        let parsed = parse_transcript(&content)?;
        let _: Option<ProgramBudget> = table.insert(program.clone(), parsed);
    }
    write_budget_table(&table, output)
}

/// Runs `measure check-budget`.
pub(crate) fn run_check<W: std::io::Write>(
    arguments: &CheckArguments<'_>,
    process: &Process<'_>,
    output: &mut W,
) -> Result<(), RunError> {
    let baseline_path = resolve(&process.root.join(arguments.baseline), Location::BaselineBudget)?;
    let candidate_path =
        resolve(&process.root.join(arguments.candidate), Location::CandidateBudget)?;
    let baseline_text =
        read_bounded_file(&baseline_path, Location::BaselineBudget, MAX_BUDGET_FILE_BYTES)?;
    let candidate_text =
        read_bounded_file(&candidate_path, Location::CandidateBudget, MAX_BUDGET_FILE_BYTES)?;
    let baseline = parse_budget_table(&baseline_text, Location::BaselineBudget)?;
    let candidate = parse_budget_table(&candidate_text, Location::CandidateBudget)?;
    let comparison = compare_budgets(&baseline, &candidate);
    for line in &comparison.excesses {
        writeln!(output, "{line}").map_err(RunError::Output)?;
    }
    writeln!(
        output,
        "budget: {} programs compared, {} excesses",
        comparison.compared,
        comparison.excesses.len()
    )
    .map_err(RunError::Output)?;
    output.flush().map_err(RunError::Output)?;
    if comparison.excesses.is_empty() {
        Ok(())
    } else {
        Err(RunError::BudgetExceeded { count: comparison.excesses.len() })
    }
}

/// Splits an option argument into its name and optional inline value.
pub(crate) fn split_option(
    position: usize,
    argument: &OsStr,
) -> Result<SplitOption<'_>, ArgumentsError> {
    let bytes = argument.as_bytes();
    if !bytes.starts_with(b"-") || bytes == b"-" || argument == crate::END_OF_OPTIONS {
        return Err(ArgumentsError::UnexpectedArgument { position });
    }
    match bytes.iter().position(|&byte| byte == b'=') {
        // reason: `equals` is the index of a byte of `bytes`, so `equals + 1 <= bytes.len()`.
        Some(equals) => Ok(SplitOption {
            inline: bytes.get(equals.saturating_add(1)..),
            name: bytes.get(..equals),
        }),
        None => Ok(SplitOption { inline: None, name: Some(bytes) }),
    }
}

/// Reads an option value from either an inline `=` slice or the next command-line argument.
pub(crate) fn next_option_value<'raw, I: Iterator<Item = (usize, &'raw OsString)>>(
    inline: Option<&'raw [u8]>,
    arguments: &mut I,
) -> Option<&'raw OsStr> {
    match inline {
        Some(value) => Some(OsStr::from_bytes(value)),
        None => arguments
            .next()
            .map(|(_, value)| value.as_os_str())
            .filter(|value| crate::is_value(value)),
    }
}

/// Parses `--entry <program>=<path>` into `(program, path)`.
fn parse_entry_value(position: usize, value: &OsStr) -> Result<(String, &Path), ArgumentsError> {
    let bytes = value.as_bytes();
    let Some(equals) = bytes.iter().position(|&byte| byte == b'=') else {
        return Err(ArgumentsError::InvalidEntry { position });
    };
    let Some(program_bytes) = bytes.get(..equals) else {
        return Err(ArgumentsError::InvalidEntry { position });
    };
    // reason: `equals` is the index of a byte in `bytes`, so `equals + 1 <= bytes.len()`.
    let Some(path_bytes) = bytes.get(equals.saturating_add(1)..) else {
        return Err(ArgumentsError::InvalidEntry { position });
    };
    if program_bytes.is_empty() || path_bytes.is_empty() {
        return Err(ArgumentsError::InvalidEntry { position });
    }
    let Ok(program) = str::from_utf8(program_bytes) else {
        return Err(ArgumentsError::InvalidEntry { position });
    };
    if program.bytes().any(|byte| matches!(byte, b'\t' | b'\n' | b'\r' | b' ')) {
        return Err(ArgumentsError::InvalidEntry { position });
    }
    Ok((String::from(program), Path::new(OsStr::from_bytes(path_bytes))))
}

/// Resolves `path` to a canonical path.
fn resolve(path: &Path, location: Location) -> Result<PathBuf, RunError> {
    path.canonicalize().map_err(|source| RunError::Resolve { location, source })
}

/// Runs `readelf --wide --symbols --relocs <elf>` and returns its standard output.
fn run_readelf(readelf: &Path, elf: &Path) -> Result<String, RunError> {
    let mut command = Command::new(readelf);
    let _: &mut Command = command.args(["--wide", "--symbols", "--relocs"]).arg(elf);
    let _: &mut Command = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = command.spawn().map_err(RunError::Spawn)?;
    let mut listing = String::new();
    let read_result = match child.stdout.take() {
        Some(stdout) => stdout.take(MAX_READELF_BYTES).read_to_string(&mut listing),
        None => Ok(0),
    };
    let status = child.wait().map_err(RunError::Spawn)?;
    let length = read_result
        .map_err(|source| RunError::Read { location: Location::CommandOutput, source })?;
    let exit_code = match (status.code(), status.signal()) {
        (Some(code), _) => code,
        // reason: signal numbers are positive, so negation is exact.
        (None, Some(signal)) => signal.saturating_neg(),
        (None, None) => return Err(RunError::UnknownStatus),
    };
    if exit_code != 0_i32 {
        return Err(RunError::ReadelfExited { exit_code });
    }
    match u64::try_from(length) {
        Ok(bytes_read) if bytes_read < MAX_READELF_BYTES => Ok(text::translate_newlines(listing)),
        Ok(_) | Err(_) => Err(RunError::TextTooLong(Location::CommandOutput)),
    }
}

/// Reads a UTF-8 file up to `limit` bytes exclusive.
fn read_bounded_file(path: &Path, location: Location, limit: u64) -> Result<String, RunError> {
    let mut content = String::new();
    let read = File::open(path).and_then(|file| file.take(limit).read_to_string(&mut content));
    let length = read.map_err(|source| RunError::Read { location, source })?;
    match u64::try_from(length) {
        Ok(bytes_read) if bytes_read < limit => Ok(text::translate_newlines(content)),
        Ok(_) | Err(_) => Err(RunError::TextTooLong(location)),
    }
}

/// Parses `readelf --wide --symbols --relocs` output into function ranges, callsites and stack bounds.
fn parse_elf_listing(listing: &str) -> Result<ElfIndex, RunError> {
    let mut state = ListingAccumulator::EMPTY;
    for (index, line) in text::Lines::new(listing).enumerate() {
        // reason: line counts are bounded by file length well below `usize::MAX`.
        let line_number = index.saturating_add(1);
        let fields: Vec<&str> = line.split_ascii_whitespace().collect();
        if is_symbol_row(&fields) {
            record_symbol_row(&fields, line_number, &mut state)?;
        } else if is_callsite_row(&fields) {
            record_callsite_row(&fields, line_number, &mut state)?;
        }
    }
    let (Some(stack_low), Some(stack_top)) = (state.stack_low, state.stack_top) else {
        return Err(RunError::MissingStackBounds);
    };
    if stack_low == 0_u32 || stack_top <= stack_low {
        return Err(RunError::MissingStackBounds);
    }
    let ranges = build_symbol_ranges(&state.entries, &state.exits)?;
    Ok(ElfIndex { callsites: state.callsites, ranges, stack_low, stack_top })
}

/// Records one symbol table row into `state`.
fn record_symbol_row(
    fields: &[&str],
    line_number: usize,
    state: &mut ListingAccumulator,
) -> Result<(), RunError> {
    let raw_address =
        fields.get(1).copied().ok_or(RunError::InvalidReadelfOutput { line: line_number })?;
    let raw_size =
        fields.get(2).copied().ok_or(RunError::InvalidReadelfOutput { line: line_number })?;
    let kind =
        fields.get(3).copied().ok_or(RunError::InvalidReadelfOutput { line: line_number })?;
    let section =
        fields.get(6).copied().ok_or(RunError::InvalidReadelfOutput { line: line_number })?;
    let name =
        fields.get(7).copied().ok_or(RunError::InvalidReadelfOutput { line: line_number })?;
    let address = parse_hex_u32(raw_address, line_number)? & !1_u32;
    let size = parse_auto_u32(raw_size, line_number)?;
    if name == STACK_LOW_SYMBOL {
        state.stack_low = Some(address);
    } else if name == STACK_TOP_SYMBOL {
        state.stack_top = Some(address);
    }
    if kind != "FUNC" || size == 0_u32 || section == "UND" {
        return Ok(());
    }
    if state.symbol_count >= MAX_SYMBOLS {
        return Err(RunError::TooManyBudgetEntries(Location::ElfImage));
    }
    let end = address.checked_add(size).ok_or(RunError::AddressOverflow)?;
    let span = SymbolSpan { end, name: String::from(name), start: address };
    state.entries.entry(address).or_insert(Vec::new()).push(span.clone());
    state.exits.entry(end).or_insert(Vec::new()).push(span);
    // reason: bounded above by `MAX_SYMBOLS`.
    state.symbol_count = state.symbol_count.saturating_add(1);
    Ok(())
}

/// Records one callsite relocation row into `state`.
fn record_callsite_row(
    fields: &[&str],
    line_number: usize,
    state: &mut ListingAccumulator,
) -> Result<(), RunError> {
    let name =
        fields.get(4).copied().ok_or(RunError::InvalidReadelfOutput { line: line_number })?;
    if !name.starts_with(EXPORT_PREFIX) {
        return Ok(());
    }
    let raw_site =
        fields.first().copied().ok_or(RunError::InvalidReadelfOutput { line: line_number })?;
    let site = parse_hex_u32(raw_site, line_number)?;
    if state.callsites.contains_key(&site) {
        return Err(RunError::DuplicateCallsite(site));
    }
    if state.callsites.len() >= MAX_CALLSITES {
        return Err(RunError::TooManyBudgetEntries(Location::ElfImage));
    }
    let _: Option<String> = state.callsites.insert(site, String::from(name));
    Ok(())
}

/// Builds sorted, non-overlapping symbol ranges from entry and exit maps.
fn build_symbol_ranges(
    entries: &BTreeMap<u32, Vec<SymbolSpan>>,
    exits: &BTreeMap<u32, Vec<SymbolSpan>>,
) -> Result<Vec<SymbolRange>, RunError> {
    let mut address_set: BTreeSet<u32> = BTreeSet::new();
    for &address in entries.keys() {
        let _: bool = address_set.insert(address);
    }
    for &address in exits.keys() {
        let _: bool = address_set.insert(address);
    }
    let addresses: Vec<u32> = address_set.into_iter().collect();
    let mut active: BTreeSet<SymbolSpan> = BTreeSet::new();
    let mut ranges: Vec<SymbolRange> = Vec::new();
    for &[start, end] in addresses.array_windows::<2>() {
        if let Some(leaving) = exits.get(&start) {
            for span in leaving {
                let _: bool = active.remove(span);
            }
        }
        if let Some(entering) = entries.get(&start) {
            for span in entering {
                let _: bool = active.insert(span.clone());
            }
        }
        if active.is_empty() {
            continue;
        }
        let exports = exported_names(entries.get(&start));
        let exported = !exports.is_empty();
        let names = if exported { exports } else { active_names(&active) };
        ranges.push(SymbolRange { end, exported, names, start });
    }
    if ranges.is_empty() {
        return Err(RunError::EmptySymbols);
    }
    Ok(ranges)
}

/// Sorted unique exported function names starting at one address.
fn exported_names(entering: Option<&Vec<SymbolSpan>>) -> Vec<String> {
    let Some(spans) = entering else { return Vec::new() };
    let mut names: BTreeSet<String> = BTreeSet::new();
    for span in spans {
        if span.name.starts_with(EXPORT_PREFIX) {
            let _: bool = names.insert(span.name.clone());
        }
    }
    names.into_iter().collect()
}

/// Sorted unique function names active on a range.
fn active_names(active: &BTreeSet<SymbolSpan>) -> Vec<String> {
    let mut names: BTreeSet<String> = BTreeSet::new();
    for span in active {
        let _: bool = names.insert(span.name.clone());
    }
    names.into_iter().collect()
}

/// Whether `fields` is a symbol table entry from `readelf --wide --symbols`.
fn is_symbol_row(fields: &[&str]) -> bool {
    let Some(first) = fields.first() else { return false };
    let Some(number) = first.strip_suffix(':') else { return false };
    fields.len() >= MIN_SYMBOL_FIELDS
        && !number.is_empty()
        && number.bytes().all(|byte| byte.is_ascii_digit())
}

/// Whether `fields` is a Thumb call or jump relocation from `readelf --wide --relocs`.
fn is_callsite_row(fields: &[&str]) -> bool {
    matches!(fields.get(2).copied(), Some("R_ARM_THM_CALL" | "R_ARM_THM_JUMP24"))
        && fields.len() >= MIN_CALLSITE_FIELDS
}

/// Strips a `0x` or `0X` hexadecimal prefix from `text`.
fn strip_hex_prefix(text: &str) -> Option<&str> {
    match text.strip_prefix("0x") {
        Some(rest) => Some(rest),
        None => text.strip_prefix("0X"),
    }
}

/// Parses an unsigned hexadecimal `u32`, accepting an optional `0x` prefix.
fn parse_hex_u32(text: &str, line: usize) -> Result<u32, RunError> {
    let digits = strip_hex_prefix(text).unwrap_or(text);
    u32::from_str_radix(digits, 16).ok().ok_or(RunError::InvalidReadelfOutput { line })
}

/// Parses a `u32` in decimal or `0x` hexadecimal form.
fn parse_auto_u32(text: &str, line: usize) -> Result<u32, RunError> {
    if let Some(hex) = strip_hex_prefix(text) {
        u32::from_str_radix(hex, 16).ok().ok_or(RunError::InvalidReadelfOutput { line })
    } else {
        text.parse::<u32>().ok().ok_or(RunError::InvalidReadelfOutput { line })
    }
}

/// Writes `symbols.tsv` in the format expected by the QEMU transcript plugin.
fn write_symbols_file(path: &Path, ranges: &[SymbolRange]) -> Result<(), RunError> {
    let mut options = OpenOptions::new();
    let _: &mut OpenOptions = options.write(true).create(true).truncate(true);
    let file = options
        .open(path)
        .map_err(|source| RunError::Create { location: Location::SymbolsFile, source })?;
    let mut writer = BufWriter::new(file);
    for range in ranges {
        let flag = u8::from(range.exported);
        let joined = range.names.join("|");
        writeln!(writer, "{:x} {:x} {flag} {joined}", range.start, range.end)
            .map_err(|source| RunError::Write { location: Location::SymbolsFile, source })?;
    }
    writer.flush().map_err(|source| RunError::Write { location: Location::SymbolsFile, source })
}

/// Writes `callsites.tsv` in the format expected by the QEMU transcript plugin.
fn write_callsites_file(path: &Path, callsites: &BTreeMap<u32, String>) -> Result<(), RunError> {
    let mut options = OpenOptions::new();
    let _: &mut OpenOptions = options.write(true).create(true).truncate(true);
    let file = options
        .open(path)
        .map_err(|source| RunError::Create { location: Location::CallsitesFile, source })?;
    let mut writer = BufWriter::new(file);
    for (address, name) in callsites {
        writeln!(writer, "{address:x} {name}")
            .map_err(|source| RunError::Write { location: Location::CallsitesFile, source })?;
    }
    writer.flush().map_err(|source| RunError::Write { location: Location::CallsitesFile, source })
}

/// Mutable state accumulated while parsing one raw transcript.
struct TranscriptAccumulator {
    /// Completed calls in return order.
    calls: Vec<CallMetric>,
    /// In-flight calls keyed by sequence number.
    open_calls: BTreeMap<u64, String>,
    /// Program total retired instructions once observed.
    total_instructions: Option<u64>,
}

/// Parses one raw transcript produced by the QEMU transcript plugin.
fn parse_transcript(content: &str) -> Result<ProgramBudget, RunError> {
    let mut state = TranscriptAccumulator {
        calls: Vec::new(),
        open_calls: BTreeMap::new(),
        total_instructions: None,
    };
    for (index, line) in text::Lines::new(content).enumerate() {
        // reason: line count is bounded by file length well below `usize::MAX`.
        let line_number = index.saturating_add(1);
        parse_transcript_line(line, line_number, &mut state)?;
    }
    let Some(total) = state.total_instructions else {
        return Err(RunError::InvalidTranscript { line: 0 });
    };
    if !state.open_calls.is_empty() || state.calls.is_empty() {
        return Err(RunError::InvalidTranscript { line: 0 });
    }
    Ok(ProgramBudget { calls: state.calls, total_instructions: total })
}

/// Parses one line of a raw QEMU transcript into `state`.
fn parse_transcript_line(
    line: &str,
    line_number: usize,
    state: &mut TranscriptAccumulator,
) -> Result<(), RunError> {
    let fields: Vec<&str> = line.split('\t').collect();
    match fields.first().copied() {
        Some("call") => parse_call_row(&fields, line_number, state),
        Some("return") => parse_return_row(&fields, line_number, state),
        Some("total") => {
            if fields.len() != 2 || state.total_instructions.is_some() {
                return Err(RunError::InvalidTranscript { line: line_number });
            }
            let total = fields
                .get(1)
                .and_then(|value| value.parse::<u64>().ok())
                .ok_or(RunError::InvalidTranscript { line: line_number })?;
            state.total_instructions = Some(total);
            Ok(())
        }
        Some("executed" | "residue") => Ok(()),
        _ => Err(RunError::InvalidTranscript { line: line_number }),
    }
}

/// Parses one `call` row from a raw QEMU transcript.
fn parse_call_row(
    fields: &[&str],
    line_number: usize,
    state: &mut TranscriptAccumulator,
) -> Result<(), RunError> {
    if fields.len() != CALL_ROW_FIELDS {
        return Err(RunError::InvalidTranscript { line: line_number });
    }
    let sequence = fields
        .get(1)
        .and_then(|value| value.parse::<u64>().ok())
        .ok_or(RunError::InvalidTranscript { line: line_number })?;
    let operation = fields
        .get(2)
        .copied()
        .filter(|name| !name.is_empty())
        .ok_or(RunError::InvalidTranscript { line: line_number })?;
    if state.open_calls.contains_key(&sequence) {
        return Err(RunError::InvalidTranscript { line: line_number });
    }
    let _: Option<String> = state.open_calls.insert(sequence, String::from(operation));
    Ok(())
}

/// Parses one `return` row from a raw QEMU transcript.
fn parse_return_row(
    fields: &[&str],
    line_number: usize,
    state: &mut TranscriptAccumulator,
) -> Result<(), RunError> {
    if fields.len() != RETURN_ROW_FIELDS {
        return Err(RunError::InvalidTranscript { line: line_number });
    }
    let sequence = fields
        .get(1)
        .and_then(|value| value.parse::<u64>().ok())
        .ok_or(RunError::InvalidTranscript { line: line_number })?;
    let instructions = fields
        .get(2)
        .and_then(|value| value.parse::<u64>().ok())
        .ok_or(RunError::InvalidTranscript { line: line_number })?;
    let peak_stack = fields
        .get(3)
        .and_then(|value| value.parse::<u32>().ok())
        .ok_or(RunError::InvalidTranscript { line: line_number })?;
    let Some(operation) = state.open_calls.remove(&sequence) else {
        return Err(RunError::InvalidTranscript { line: line_number });
    };
    if state.calls.len() >= MAX_PROGRAM_CALLS {
        return Err(RunError::TooManyBudgetEntries(Location::Transcript));
    }
    state.calls.push(CallMetric { instructions, operation, peak_stack });
    Ok(())
}

/// Writes `table` in canonical TSV form and flushes `output`.
fn write_budget_table<W: std::io::Write>(
    table: &BudgetTable,
    output: &mut W,
) -> Result<(), RunError> {
    writeln!(output, "{BUDGET_HEADER}").map_err(RunError::Output)?;
    for (program, budget) in table {
        writeln!(
            output,
            "{program}\t{KIND_TOTAL}\t0\t{TOTAL_OPERATION}\t{}\t0",
            budget.total_instructions
        )
        .map_err(RunError::Output)?;
        for (index, call) in budget.calls.iter().enumerate() {
            writeln!(
                output,
                "{program}\t{KIND_CALL}\t{index}\t{}\t{}\t{}",
                call.operation, call.instructions, call.peak_stack
            )
            .map_err(RunError::Output)?;
        }
    }
    output.flush().map_err(RunError::Output)
}

/// Mutable state accumulated while parsing a serialized budget TSV table.
struct BudgetTableAccumulator {
    /// Per-program call vectors.
    calls_by_program: BTreeMap<String, Vec<CallMetric>>,
    /// Per-program total instruction counts.
    totals: BTreeMap<String, u64>,
}

/// Parses a serialized budget TSV table.
fn parse_budget_table(content: &str, location: Location) -> Result<BudgetTable, RunError> {
    let mut lines = text::Lines::new(content);
    let Some(header) = lines.next() else {
        return Err(RunError::InvalidBudget { location, line: 1 });
    };
    if header != BUDGET_HEADER {
        return Err(RunError::InvalidBudget { location, line: 1 });
    }
    let mut state =
        BudgetTableAccumulator { calls_by_program: BTreeMap::new(), totals: BTreeMap::new() };
    for (offset, line) in lines.enumerate() {
        // reason: header is line 1, so data rows start at line 2.
        let line_number = offset.saturating_add(2);
        parse_budget_row(line, line_number, location, &mut state)?;
    }
    if state.totals.is_empty() || state.totals.len() != state.calls_by_program.len() {
        return Err(RunError::InvalidBudget { location, line: 0 });
    }
    let mut table: BudgetTable = BTreeMap::new();
    for (program, total_instructions) in state.totals {
        let Some(calls) = state.calls_by_program.remove(&program) else {
            return Err(RunError::InvalidBudget { location, line: 0 });
        };
        if calls.is_empty() {
            return Err(RunError::InvalidBudget { location, line: 0 });
        }
        let _: Option<ProgramBudget> =
            table.insert(program, ProgramBudget { calls, total_instructions });
    }
    Ok(table)
}

/// Parses one data row of a serialized budget TSV table into `state`.
fn parse_budget_row(
    line: &str,
    line_number: usize,
    location: Location,
    state: &mut BudgetTableAccumulator,
) -> Result<(), RunError> {
    let fields: Vec<&str> = line.split('\t').collect();
    if fields.len() != BUDGET_ROW_FIELDS {
        return Err(RunError::InvalidBudget { location, line: line_number });
    }
    let program = fields
        .first()
        .copied()
        .filter(|name| !name.is_empty())
        .ok_or(RunError::InvalidBudget { location, line: line_number })?;
    let kind =
        fields.get(1).copied().ok_or(RunError::InvalidBudget { location, line: line_number })?;
    let row_index = fields
        .get(2)
        .and_then(|value| value.parse::<usize>().ok())
        .ok_or(RunError::InvalidBudget { location, line: line_number })?;
    let operation = fields
        .get(3)
        .copied()
        .filter(|name| !name.is_empty())
        .ok_or(RunError::InvalidBudget { location, line: line_number })?;
    let instructions = fields
        .get(4)
        .and_then(|value| value.parse::<u64>().ok())
        .ok_or(RunError::InvalidBudget { location, line: line_number })?;
    let peak_stack = fields
        .get(5)
        .and_then(|value| value.parse::<u32>().ok())
        .ok_or(RunError::InvalidBudget { location, line: line_number })?;

    let is_new_program =
        !state.totals.contains_key(program) && !state.calls_by_program.contains_key(program);
    if is_new_program && state.totals.len().max(state.calls_by_program.len()) >= MAX_PROGRAMS {
        return Err(RunError::TooManyBudgetEntries(location));
    }
    match kind {
        KIND_TOTAL => {
            let valid_fields =
                row_index == 0 && operation == TOTAL_OPERATION && peak_stack == 0_u32;
            if !valid_fields || state.totals.contains_key(program) {
                return Err(RunError::InvalidBudget { location, line: line_number });
            }
            let _: Option<u64> = state.totals.insert(String::from(program), instructions);
            Ok(())
        }
        KIND_CALL => {
            let list = state.calls_by_program.entry(String::from(program)).or_insert(Vec::new());
            if row_index != list.len() {
                return Err(RunError::InvalidBudget { location, line: line_number });
            }
            if list.len() >= MAX_PROGRAM_CALLS {
                return Err(RunError::TooManyBudgetEntries(location));
            }
            list.push(CallMetric { instructions, operation: String::from(operation), peak_stack });
            Ok(())
        }
        _ => Err(RunError::InvalidBudget { location, line: line_number }),
    }
}

/// Compares `candidate` against `baseline` for every program.
fn compare_budgets(baseline: &BudgetTable, candidate: &BudgetTable) -> BudgetComparison {
    let mut keys: BTreeSet<&str> = BTreeSet::new();
    for key in baseline.keys() {
        let _: bool = keys.insert(key.as_str());
    }
    for key in candidate.keys() {
        let _: bool = keys.insert(key.as_str());
    }
    let mut compared: usize = 0;
    let mut excesses: Vec<String> = Vec::new();
    for key in keys {
        match (baseline.get(key), candidate.get(key)) {
            (Some(_), None) => excesses.push(format!("{key}: missing from candidate")),
            (None, Some(_)) => excesses.push(format!("{key}: unexpected program in candidate")),
            (Some(base), Some(cand)) => {
                // reason: each table holds at most `MAX_PROGRAMS` entries, so `compared` cannot wrap.
                compared = compared.saturating_add(1);
                compare_program(key, base, cand, &mut excesses);
            }
            (None, None) => {}
        }
    }
    BudgetComparison { compared, excesses }
}

/// Compares one program's candidate measurements against its baseline.
fn compare_program(
    key: &str,
    baseline: &ProgramBudget,
    candidate: &ProgramBudget,
    excesses: &mut Vec<String>,
) {
    // reason: when lengths differ, `zip` inspects the shared prefix up to the shorter length.
    let first_mismatch = baseline
        .calls
        .iter()
        .zip(&candidate.calls)
        .enumerate()
        .find(|(_, (base_call, cand_call))| base_call.operation != cand_call.operation);
    if baseline.calls.len() != candidate.calls.len() || first_mismatch.is_some() {
        excesses.push(format!(
            "{key}: call sequence differs (baseline {} calls, candidate {} calls)",
            baseline.calls.len(),
            candidate.calls.len()
        ));
        if let Some((index, (base_call, cand_call))) = first_mismatch {
            excesses.push(format!(
                "{key} call {index}: expected {}, found {}",
                base_call.operation, cand_call.operation
            ));
        }
    } else {
        let check_call_instructions = key.ends_with(RETAINED_SUFFIX);
        // reason: the `if` branch above guarantees `baseline.calls.len() == candidate.calls.len()`.
        for (index, (base_call, cand_call)) in
            baseline.calls.iter().zip(&candidate.calls).enumerate()
        {
            if cand_call.peak_stack > base_call.peak_stack {
                excesses.push(format!(
                    "{key} call {index} {}: peak stack {} > {}",
                    base_call.operation, cand_call.peak_stack, base_call.peak_stack
                ));
            }
            if check_call_instructions && cand_call.instructions > base_call.instructions {
                excesses.push(format!(
                    "{key} call {index} {}: instructions {} > {}",
                    base_call.operation, cand_call.instructions, base_call.instructions
                ));
            }
        }
    }
    if candidate.total_instructions > baseline.total_instructions {
        excesses.push(format!(
            "{key}: total instructions {} > {}",
            candidate.total_instructions, baseline.total_instructions
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds command-line arguments from slices.
    fn arguments(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    #[test]
    fn index_arguments_parse_both_option_forms() {
        let raw = arguments(&["--readelf=readelf", "--elf", "a.elf", "--out-dir=out"]);
        let parsed = IndexArguments::parse(&raw).unwrap();
        assert_eq!(parsed.readelf, OsStr::new("readelf"));
        assert_eq!(parsed.elf, Path::new("a.elf"));
        assert_eq!(parsed.output_directory, Path::new("out"));
    }

    #[test]
    fn summarize_arguments_collect_multiple_entries_and_reject_duplicates() {
        let raw =
            arguments(&["--entry", "soft/kat_full=soft.tsv", "--entry=hard/retained=hard.tsv"]);
        let parsed = SummarizeArguments::parse(&raw).unwrap();
        assert_eq!(parsed.entries.len(), 2);
        assert_eq!(parsed.entries.get("soft/kat_full"), Some(&Path::new("soft.tsv")));
        assert_eq!(parsed.entries.get("hard/retained"), Some(&Path::new("hard.tsv")));

        let duplicate = arguments(&["--entry", "a=1", "--entry", "a=2"]);
        assert_eq!(
            SummarizeArguments::parse(&duplicate),
            Err(ArgumentsError::DuplicateOption { position: 4 })
        );
        let malformed = arguments(&["--entry", "no_equals"]);
        assert_eq!(
            SummarizeArguments::parse(&malformed),
            Err(ArgumentsError::InvalidEntry { position: 2 })
        );
    }

    #[test]
    fn check_arguments_parse_and_reject_missing_options() {
        let raw = arguments(&["--baseline", "base.tsv", "--candidate=cand.tsv"]);
        let parsed = CheckArguments::parse(&raw).unwrap();
        assert_eq!(parsed.baseline, Path::new("base.tsv"));
        assert_eq!(parsed.candidate, Path::new("cand.tsv"));

        let missing = arguments(&["--baseline", "base.tsv"]);
        assert_eq!(
            CheckArguments::parse(&missing),
            Err(ArgumentsError::MissingOption { name: "--candidate" })
        );
    }

    #[test]
    fn parse_elf_listing_extracts_ranges_callsites_and_stack_bounds() {
        let listing = "\
Relocation section '.rel.text' at offset 0x100 contains 2 entries:
 Offset     Info    Type                Sym. Value  Symbol's Name
00001010  0000010a R_ARM_THM_CALL         00002001   bittensor_metal_version
00001020  0000021e R_ARM_THM_JUMP24       00002001   bittensor_metal_status_name
00001030  0000030a R_ARM_THM_CALL         00003001   internal_helper

Symbol table '.symtab' contains 6 entries:
   Num:    Value  Size Type    Bind   Vis      Ndx Name
     0: 00000000     0 NOTYPE  LOCAL  DEFAULT  UND
     1: 20000000     0 NOTYPE  GLOBAL DEFAULT    4 __stack_limit
     2: 20010000     0 NOTYPE  GLOBAL DEFAULT    4 __stack_top
     3: 00002001    16 FUNC    GLOBAL DEFAULT    1 bittensor_metal_version
     4: 00002001    16 FUNC    GLOBAL DEFAULT    1 bittensor_metal_status_name
     5: 00003001  0x20 FUNC    LOCAL  DEFAULT    1 internal_helper
";
        let index = parse_elf_listing(listing).unwrap();
        assert_eq!(index.stack_low, 0x2000_0000);
        assert_eq!(index.stack_top, 0x2001_0000);
        assert_eq!(index.callsites.len(), 2);
        assert_eq!(index.callsites.get(&0x1010), Some(&String::from("bittensor_metal_version")));
        assert_eq!(
            index.callsites.get(&0x1020),
            Some(&String::from("bittensor_metal_status_name"))
        );
        assert_eq!(index.ranges.len(), 2);
        assert_eq!(
            index.ranges.first(),
            Some(&SymbolRange {
                end: 0x2010,
                exported: true,
                names: vec![
                    String::from("bittensor_metal_status_name"),
                    String::from("bittensor_metal_version"),
                ],
                start: 0x2000,
            })
        );
        assert_eq!(
            index.ranges.get(1),
            Some(&SymbolRange {
                end: 0x3020,
                exported: false,
                names: vec![String::from("internal_helper")],
                start: 0x3000,
            })
        );
    }

    #[test]
    fn parse_elf_listing_rejects_duplicate_callsite_and_missing_stack_bounds() {
        let duplicate = "\
00001010  0000010a R_ARM_THM_CALL         00002001   bittensor_metal_version
00001010  0000020a R_ARM_THM_CALL         00002001   bittensor_metal_status_name
";
        assert!(matches!(parse_elf_listing(duplicate), Err(RunError::DuplicateCallsite(0x1010))));

        let no_stack = "1: 00002001 16 FUNC GLOBAL DEFAULT 1 bittensor_metal_version\n";
        assert!(matches!(parse_elf_listing(no_stack), Err(RunError::MissingStackBounds)));
    }

    #[test]
    fn parse_transcript_matches_nested_calls_and_total() {
        let raw = "\
call\t1\tbittensor_metal_outer
call\t2\tbittensor_metal_inner
return\t2\t40\t16
return\t1\t100\t32
executed\tbittensor_metal_outer
total\t500
";
        let parsed = parse_transcript(raw).unwrap();
        assert_eq!(parsed.total_instructions, 500);
        assert_eq!(parsed.calls.len(), 2);
        assert_eq!(
            parsed.calls.first(),
            Some(&CallMetric {
                instructions: 40,
                operation: String::from("bittensor_metal_inner"),
                peak_stack: 16,
            })
        );
        assert_eq!(
            parsed.calls.get(1),
            Some(&CallMetric {
                instructions: 100,
                operation: String::from("bittensor_metal_outer"),
                peak_stack: 32,
            })
        );
    }

    #[test]
    fn parse_transcript_rejects_unreturned_call_or_missing_total() {
        assert!(matches!(
            parse_transcript("call\t1\tbittensor_metal_version\ntotal\t10\n"),
            Err(RunError::InvalidTranscript { line: 0 })
        ));
        assert!(matches!(
            parse_transcript("call\t1\tbittensor_metal_version\nreturn\t1\t5\t8\n"),
            Err(RunError::InvalidTranscript { line: 0 })
        ));
    }

    #[test]
    fn budget_table_round_trips_and_compares_all_rules() {
        let mut baseline: BudgetTable = BTreeMap::new();
        let _: Option<ProgramBudget> = baseline.insert(
            String::from("hard/kat_full"),
            ProgramBudget {
                calls: vec![CallMetric {
                    instructions: 20,
                    operation: String::from("bittensor_metal_version"),
                    peak_stack: 8,
                }],
                total_instructions: 1000,
            },
        );
        let _: Option<ProgramBudget> = baseline.insert(
            String::from("hard/retained"),
            ProgramBudget {
                calls: vec![CallMetric {
                    instructions: 200,
                    operation: String::from("bittensor_metal_crypto_sr25519_sign"),
                    peak_stack: 256,
                }],
                total_instructions: 5000,
            },
        );
        let mut serialized: Vec<u8> = Vec::new();
        write_budget_table(&baseline, &mut serialized).unwrap();
        let text = String::from_utf8(serialized).unwrap();
        let reparsed = parse_budget_table(&text, Location::BaselineBudget).unwrap();
        assert_eq!(reparsed, baseline);

        let clean = compare_budgets(&baseline, &reparsed);
        assert_eq!(clean.compared, 2);
        assert_eq!(clean.excesses, Vec::<String>::new());

        let mut candidate = baseline.clone();
        if let Some(kat) = candidate.get_mut("hard/kat_full") {
            kat.total_instructions = 1048;
            if let Some(first) = kat.calls.first_mut() {
                first.peak_stack = 16;
            }
        }
        if let Some(retained) = candidate.get_mut("hard/retained")
            && let Some(first) = retained.calls.first_mut()
        {
            first.instructions = 205;
        }
        let failed = compare_budgets(&baseline, &candidate);
        assert_eq!(failed.compared, 2);
        assert_eq!(
            failed.excesses,
            vec![
                String::from("hard/kat_full call 0 bittensor_metal_version: peak stack 16 > 8"),
                String::from("hard/kat_full: total instructions 1048 > 1000"),
                String::from(
                    "hard/retained call 0 bittensor_metal_crypto_sr25519_sign: instructions 205 > 200"
                ),
            ]
        );
    }

    #[test]
    fn compare_budgets_reports_call_sequence_and_program_mismatches() {
        let mut baseline: BudgetTable = BTreeMap::new();
        let _: Option<ProgramBudget> = baseline.insert(
            String::from("soft/kat_full"),
            ProgramBudget {
                calls: vec![CallMetric {
                    instructions: 10,
                    operation: String::from("bittensor_metal_version"),
                    peak_stack: 8,
                }],
                total_instructions: 100,
            },
        );
        let mut candidate: BudgetTable = BTreeMap::new();
        let _: Option<ProgramBudget> = candidate.insert(
            String::from("soft/kat_full"),
            ProgramBudget {
                calls: vec![CallMetric {
                    instructions: 10,
                    operation: String::from("bittensor_metal_status_name"),
                    peak_stack: 8,
                }],
                total_instructions: 100,
            },
        );
        let _: Option<ProgramBudget> = candidate.insert(
            String::from("soft/extra"),
            ProgramBudget {
                calls: vec![CallMetric {
                    instructions: 5,
                    operation: String::from("bittensor_metal_version"),
                    peak_stack: 0,
                }],
                total_instructions: 50,
            },
        );
        let comparison = compare_budgets(&baseline, &candidate);
        assert_eq!(comparison.compared, 1);
        assert_eq!(
            comparison.excesses,
            vec![
                String::from("soft/extra: unexpected program in candidate"),
                String::from(
                    "soft/kat_full: call sequence differs (baseline 1 calls, candidate 1 calls)"
                ),
                String::from(
                    "soft/kat_full call 0: expected bittensor_metal_version, found bittensor_metal_status_name"
                ),
            ]
        );
    }
}
