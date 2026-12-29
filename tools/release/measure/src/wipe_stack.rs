//! Cortex-M33 `timing::wipe_stack` depth and MSP stack-headroom verification.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::{OsStr, OsString};
use std::io::Read as _;
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::{ArgumentsError, Location, Process, RunError, budget, path, text};

/// Default Cortex-M33 MSP stack ceiling in bytes (32 KiB).
pub(crate) const DEFAULT_STACK_CEILING: u32 = 32_768;

/// Bytes per 32-bit Thumb-2 stack word.
const WORD_BYTES: u32 = 4;

/// Bytes per double-precision VFP register saved by `vpush` or `vstmdb`.
const DOUBLE_REG_BYTES: u32 = 8;

/// Prefix of every monomorphized `bittensor_timing::wipe_stack::<WORDS>` symbol in demangled disassembly.
const WIPE_STACK_PREFIX: &str = "bittensor_timing::wipe_stack::<";

/// Demangled symbol name of the volatile word-wiping loop called by `timing::wipe_stack`.
const WIPE_WORDS_SYMBOL: &str = "bittensor_timing::wipe_words";

/// Most bytes read from `objdump` disassembly output, exclusive (512 MiB).
const MAX_OBJDUMP_BYTES: u64 = 1 << 29;

/// Most functions parsed from one Cortex-M33 ELF image.
const MAX_FUNCTIONS: usize = 1 << 20;

/// Most distinct direct callees recorded for one function.
const MAX_CALLS_PER_FUNCTION: usize = 1 << 16;

/// Documented residue depth below `bittensor_timelock::ibe::encrypt`'s frame (`core/timelock/src/ibe.rs`).
const IBE_ENCRYPT_RESIDUE_BYTES: u32 = 2_472;

/// Documented residue depth below `bittensor_crypto::suri::derive_seed_path_into`'s frame
/// (`core/crypto/src/suri.rs`).
const SURI_SEED_PATH_RESIDUE_BYTES: u32 = 20;

/// Expected word count for `bittensor_crypto::suri::derive_seed_path_into` when inlined into its C export.
const SURI_SEED_PATH_WORDS: u32 = 40;

/// Expected word count for `CanonicalScalar::mul_add_into` when inlined into signing functions.
const MUL_ADD_WORDS: u32 = 210;

/// Arguments of `measure check-wipe-stack`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CheckWipeStackArguments<'raw> {
    /// Linked Cortex-M33 ELF image to inspect.
    pub elf: &'raw Path,
    /// The `objdump` executable, a path or a name looked up in `PATH`.
    pub objdump: &'raw OsStr,
    /// Maximum permitted stack depth in bytes for MSP safety.
    pub stack_ceiling: u32,
}

/// Optional slots parsed for `measure check-wipe-stack`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CheckWipeStackOptions<'raw> {
    /// Value of `--elf`.
    elf: Option<&'raw OsStr>,
    /// Value of `--objdump`.
    objdump: Option<&'raw OsStr>,
    /// Value of `--stack-ceiling`.
    stack_ceiling: Option<(usize, &'raw OsStr)>,
}

impl CheckWipeStackOptions<'_> {
    /// No option given.
    const EMPTY: Self = Self { elf: None, objdump: None, stack_ceiling: None };
}

impl<'raw> CheckWipeStackArguments<'raw> {
    /// Parses the arguments that follow `check-wipe-stack`.
    pub(crate) fn parse(raw: &'raw [OsString]) -> Result<Self, ArgumentsError> {
        let mut options = CheckWipeStackOptions::EMPTY;
        let mut arguments = (2..).zip(raw);
        // Bound: each pass consumes one or two command-line arguments.
        while let Some((position, argument)) = arguments.next() {
            let split = budget::split_option(position, argument)?;
            let value = budget::next_option_value(split.inline, &mut arguments)
                .ok_or(ArgumentsError::MissingValue { position })?;
            match split.name {
                Some(b"--elf") => assign_once(&mut options.elf, value, position)?,
                Some(b"--objdump") => assign_once(&mut options.objdump, value, position)?,
                Some(b"--stack-ceiling") => {
                    if options.stack_ceiling.is_some() {
                        return Err(ArgumentsError::DuplicateOption { position });
                    }
                    options.stack_ceiling = Some((position, value));
                }
                _ => return Err(ArgumentsError::UnknownOption { position }),
            }
        }
        let stack_ceiling = match options.stack_ceiling {
            Some((position, raw_ceiling)) => parse_ceiling(position, raw_ceiling)?,
            None => DEFAULT_STACK_CEILING,
        };
        Ok(Self {
            elf: crate::required(options.elf, "--elf")?,
            objdump: options.objdump.ok_or(ArgumentsError::MissingOption { name: "--objdump" })?,
            stack_ceiling,
        })
    }
}

/// One disassembled Thumb-2 function in a linked Cortex-M33 ELF image.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Function {
    /// Entry address of the function.
    address: u32,
    /// Distinct direct call or tail-call target addresses outside this function.
    calls: BTreeSet<u32>,
    /// Total static stack frame bytes allocated by the function (`push_bytes + sub_sp_bytes`).
    frame_bytes: u32,
    /// Demangled symbol name.
    name: String,
    /// Stack bytes decremented by register pushes (`push`, `vpush`, `stmdb sp!`, pre-indexed stores).
    push_bytes: u32,
    /// Stack bytes decremented by immediate `sub sp` instructions.
    sub_sp_bytes: u32,
    /// Distinct direct non-call branch (`b`, `b.w`, `b.n`) target addresses outside this function.
    tail_branches: BTreeSet<u32>,
}

/// One monomorphized `bittensor_timing::wipe_stack::<WORDS>` instantiation found in the ELF.
#[derive(Debug, Clone, PartialEq, Eq)]
struct WipeInstantiation {
    /// Entry address of the instantiation.
    address: u32,
    /// Whether the instantiation invokes `bittensor_timing::wipe_words`.
    calls_wipe_words: bool,
    /// Stack bytes subtracted by `sub sp` inside `wipe_stack::<WORDS>`.
    sub_sp_bytes: u32,
    /// Full static stack depth of the instantiation including `bittensor_timing::wipe_words`.
    total_depth: u32,
    /// Byte size requested by the `WORDS` const generic (`words * 4`).
    wipe_bytes: u32,
    /// Const generic `WORDS` argument parsed from the symbol name.
    words: u32,
}

/// Verification report for one `(caller, bittensor_timing::wipe_stack::<WORDS>)` call site.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SiteReport {
    /// Maximum static callee depth checked against the wipe depth.
    callee_depth: u32,
    /// Own static stack frame of the caller.
    caller_frame: u32,
    /// Demangled name of the caller.
    caller_name: String,
    /// Maximum static depth from any entry root down through the caller's own frame.
    entry_depth: u32,
    /// Failure reasons for this call site, empty when the site passes.
    failures: Vec<String>,
    /// Requested wipe byte extent (`words * 4`).
    wipe_bytes: u32,
    /// Total stack depth of `bittensor_timing::wipe_stack::<WORDS>` including `wipe_words`.
    wipe_total: u32,
    /// Const generic `WORDS` argument of the invoked `wipe_stack`.
    words: u32,
}

/// Aggregate result of checking every `timing::wipe_stack` instantiation and call site in an ELF.
#[derive(Debug, Clone, PartialEq, Eq)]
struct VerificationReport {
    /// Failure diagnostics not tied to a single call site (e.g., malformed `wipe_stack` body).
    global_failures: Vec<String>,
    /// Number of `bittensor_timing::wipe_stack::<WORDS>` instantiations found in the ELF.
    instantiations: usize,
    /// Per-call-site measurements and verdicts, ordered by caller name then `words`.
    sites: Vec<SiteReport>,
}

impl VerificationReport {
    /// Total number of failed checks across instantiations and call sites.
    fn failure_count(&self) -> usize {
        let mut count = self.global_failures.len();
        for site in &self.sites {
            // reason: bounded by the number of checks per site across bounded functions.
            count = count.saturating_add(site.failures.len());
        }
        count
    }
}

/// Which callees of a `wipe_stack` caller are checked for sufficiency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CalleeScope {
    /// Every non-`wipe_stack` callee must fit within `wipe_bytes`.
    AllCallees,
    /// `bittensor_timelock::ibe::decrypt`: checks `open_verified` (public `verify_pulse` and G2 decode precede it).
    IbeDecrypt,
    /// `bittensor_timelock::ibe::encrypt`: checks `write_ciphertext`, `finish_header`'s frame, and residue floor.
    IbeEncrypt,
    /// `CanonicalScalar::mul_add_into` inlined into signing: checks `mul_add_reduced_into` against `wipe_total`.
    MulAddInlined,
    /// `bittensor_crypto::suri::derive_seed_path_into`: checks the documented 20-byte residue floor.
    SuriSeedPath,
}

/// Whether a direct control-flow transfer preserves or pops the caller's stack frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BranchKind {
    /// A call with link (`bl`, `bl.w`) that keeps the caller's frame live.
    Call,
    /// An unconditional branch (`b`, `b.w`, `b.n`) used for jumps or sibling tail calls.
    Tail,
}

/// Runs `measure check-wipe-stack`.
pub(crate) fn run_check<W: std::io::Write>(
    arguments: &CheckWipeStackArguments<'_>,
    process: &Process<'_>,
    output: &mut W,
) -> Result<(), RunError> {
    let objdump_path = path::which(arguments.objdump, process.search_path, process.root)
        .ok_or(RunError::ObjdumpNotFound)?;
    let objdump = crate::resolve(&process.root.join(objdump_path), Location::Objdump)?;
    let elf = crate::resolve(&process.root.join(arguments.elf), Location::ElfImage)?;
    let disassembly = run_objdump(&objdump, &elf)?;
    let functions = parse_disassembly(&disassembly)?;
    let report = verify_functions(&functions, arguments.stack_ceiling)?;
    write_report(&report, arguments.stack_ceiling, output)?;
    let failures = report.failure_count();
    if failures == 0 { Ok(()) } else { Err(RunError::WipeStackMismatch { count: failures }) }
}

/// Stores `value` into `slot` or returns [`ArgumentsError::DuplicateOption`].
fn assign_once<'raw>(
    slot: &mut Option<&'raw OsStr>,
    value: &'raw OsStr,
    position: usize,
) -> Result<(), ArgumentsError> {
    if slot.is_some() {
        return Err(ArgumentsError::DuplicateOption { position });
    }
    *slot = Some(value);
    Ok(())
}

/// Parses `--stack-ceiling` as a nonzero `u32` byte count.
fn parse_ceiling(position: usize, raw: &OsStr) -> Result<u32, ArgumentsError> {
    let Some(text) = raw.to_str() else {
        return Err(ArgumentsError::InvalidStackCeiling { position });
    };
    let Ok(bytes) = text.parse::<u32>() else {
        return Err(ArgumentsError::InvalidStackCeiling { position });
    };
    if bytes == 0_u32 {
        return Err(ArgumentsError::InvalidStackCeiling { position });
    }
    Ok(bytes)
}

/// Runs `objdump -d -C <elf>` and returns its standard output.
fn run_objdump(objdump: &Path, elf: &Path) -> Result<String, RunError> {
    let mut command = Command::new(objdump);
    let _: &mut Command = command.args(["-d", "-C"]).arg(elf);
    let _: &mut Command = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = command.spawn().map_err(RunError::Spawn)?;
    let mut listing = String::new();
    let read_result = match child.stdout.take() {
        Some(stdout) => stdout.take(MAX_OBJDUMP_BYTES).read_to_string(&mut listing),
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
        return Err(RunError::ObjdumpExited { exit_code });
    }
    match u64::try_from(length) {
        Ok(bytes_read) if bytes_read < MAX_OBJDUMP_BYTES => Ok(text::translate_newlines(listing)),
        Ok(_) | Err(_) => Err(RunError::TextTooLong(Location::CommandOutput)),
    }
}

/// Parses demangled Thumb-2 disassembly into functions keyed by entry address.
fn parse_disassembly(disassembly: &str) -> Result<BTreeMap<u32, Function>, RunError> {
    let mut functions: BTreeMap<u32, Function> = BTreeMap::new();
    let mut current_address: Option<u32> = None;
    for line in text::Lines::new(disassembly) {
        if let Some((address, name)) = parse_function_header(line) {
            if !functions.contains_key(&address) && functions.len() >= MAX_FUNCTIONS {
                return Err(RunError::TooManyBudgetEntries(Location::ElfImage));
            }
            if let Entry::Vacant(vacant) = functions.entry(address) {
                let _: &mut Function = vacant.insert(Function {
                    address,
                    calls: BTreeSet::new(),
                    frame_bytes: 0,
                    name: String::from(name),
                    push_bytes: 0,
                    sub_sp_bytes: 0,
                    tail_branches: BTreeSet::new(),
                });
            }
            current_address = Some(address);
            continue;
        }
        let Some(address) = current_address else { continue };
        let Some(function) = functions.get_mut(&address) else { continue };
        parse_instruction_line(line, function)?;
    }
    for function in functions.values_mut() {
        function.frame_bytes = function
            .push_bytes
            .checked_add(function.sub_sp_bytes)
            .ok_or(RunError::AddressOverflow)?;
    }
    Ok(functions)
}

/// Parses a function header line `<hex_addr> <<name>>:` into `(address, name)`.
fn parse_function_header(line: &str) -> Option<(u32, &str)> {
    let trimmed = line.strip_suffix(">:")?;
    let (raw_address, name) = trimmed.split_once(" <")?;
    if raw_address.is_empty()
        || name.is_empty()
        || !raw_address.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return None;
    }
    let address = u32::from_str_radix(raw_address, 16).ok()?;
    Some((address, name))
}

/// Updates `function`'s stack-frame accounting and direct call set from one instruction line.
fn parse_instruction_line(line: &str, function: &mut Function) -> Result<(), RunError> {
    let mut columns = line.split('\t');
    let _ = columns.next();
    let _ = columns.next();
    let Some(mnemonic) = columns.next().map(str::trim_ascii).filter(|text| !text.is_empty()) else {
        return Ok(());
    };
    let operands = columns.next().map(strip_asm_comment).unwrap_or("");
    if let Some(push_delta) = parse_push_bytes(mnemonic, operands)? {
        function.push_bytes =
            function.push_bytes.checked_add(push_delta).ok_or(RunError::AddressOverflow)?;
    } else if let Some(sub_delta) = parse_sub_sp_bytes(mnemonic, operands) {
        function.sub_sp_bytes =
            function.sub_sp_bytes.checked_add(sub_delta).ok_or(RunError::AddressOverflow)?;
    } else if let Some((kind, target)) = parse_branch_target(mnemonic, operands)
        && target != function.address
    {
        if !function.calls.contains(&target) && function.calls.len() >= MAX_CALLS_PER_FUNCTION {
            return Err(RunError::TooManyBudgetEntries(Location::ElfImage));
        }
        let _: bool = function.calls.insert(target);
        if kind == BranchKind::Tail {
            let _: bool = function.tail_branches.insert(target);
        }
    }
    Ok(())
}

/// Strips trailing `@ ...` or `; ...` disassembly comments from `operands`.
fn strip_asm_comment(operands: &str) -> &str {
    let without_at = operands.split('@').next().unwrap_or(operands);
    let without_semi = without_at.split(';').next().unwrap_or(without_at);
    without_semi.trim_ascii()
}

/// Returns the stack bytes pushed by a Thumb-2 push/store-decrement instruction, if applicable.
fn parse_push_bytes(mnemonic: &str, operands: &str) -> Result<Option<u32>, RunError> {
    match mnemonic {
        "push" | "push.w" => count_core_register_bytes(operands).map(Some),
        "vpush" | "vpush.w" => count_vfp_register_bytes(operands).map(Some),
        "stmdb" | "stmdb.w" | "stmfd" | "stmfd.w" => match operands.strip_prefix("sp!,") {
            Some(rest) => count_core_register_bytes(rest.trim_ascii()).map(Some),
            None => Ok(None),
        },
        "vstmdb" | "vstmdb.w" => match operands.strip_prefix("sp!,") {
            Some(rest) => count_vfp_register_bytes(rest.trim_ascii()).map(Some),
            None => Ok(None),
        },
        "str" | "str.w" | "strd" => Ok(parse_preindexed_sp_store(operands)),
        _ => Ok(None),
    }
}

/// Counts bytes pushed by a `{r0, r1, ...}` core register list.
fn count_core_register_bytes(list: &str) -> Result<u32, RunError> {
    let Some(inner) = strip_braces(list) else { return Ok(0) };
    let mut count: u32 = 0;
    for entry in inner.split(',') {
        if !entry.trim_ascii().is_empty() {
            count = count.checked_add(1).ok_or(RunError::AddressOverflow)?;
        }
    }
    count.checked_mul(WORD_BYTES).ok_or(RunError::AddressOverflow)
}

/// Counts bytes pushed by a `{d8-d11}` or `{s16, s17}` VFP register list.
fn count_vfp_register_bytes(list: &str) -> Result<u32, RunError> {
    let Some(inner) = strip_braces(list) else { return Ok(0) };
    let mut total: u32 = 0;
    for item in inner.split(',') {
        let token = item.trim_ascii();
        if token.is_empty() {
            continue;
        }
        let entry_bytes = parse_vfp_register_item(token)?;
        total = total.checked_add(entry_bytes).ok_or(RunError::AddressOverflow)?;
    }
    Ok(total)
}

/// Counts bytes for one VFP register or register range (`d8`, `d8-d11`, `s16-s19`).
fn parse_vfp_register_item(token: &str) -> Result<u32, RunError> {
    if let Some((start, end)) = token.split_once('-') {
        let Some((prefix, width)) = vfp_prefix_width(start) else { return Ok(0) };
        let Some(first) = start.strip_prefix(prefix).and_then(|digits| digits.parse::<u32>().ok())
        else {
            return Ok(0);
        };
        let Some(last) = end.strip_prefix(prefix).and_then(|digits| digits.parse::<u32>().ok())
        else {
            return Ok(0);
        };
        let Some(span) = last.checked_sub(first).and_then(|diff| diff.checked_add(1)) else {
            return Ok(0);
        };
        return span.checked_mul(width).ok_or(RunError::AddressOverflow);
    }
    Ok(vfp_prefix_width(token).map(|(_, width)| width).unwrap_or(0))
}

/// Returns the VFP register bank prefix and per-register byte width.
fn vfp_prefix_width(token: &str) -> Option<(char, u32)> {
    if token.starts_with('d') {
        Some(('d', DOUBLE_REG_BYTES))
    } else if token.starts_with('s') {
        Some(('s', WORD_BYTES))
    } else {
        None
    }
}

/// Extracts the inner register list inside `{...}`.
fn strip_braces(text: &str) -> Option<&str> {
    let open = text.find('{')?;
    let close = text.rfind('}')?;
    text.get(open.checked_add(1)?..close)
}

/// Extracts `N` from a pre-indexed stack store `..., [sp, #-N]!`.
fn parse_preindexed_sp_store(operands: &str) -> Option<u32> {
    let (_, rest) = operands.split_once("[sp, #-")?;
    let (digits, _) = rest.split_once("]!")?;
    parse_immediate_u32(digits.trim_ascii())
}

/// Returns the immediate byte decrement of `sub sp, #N` / `sub.w sp, sp, #N` / `subw sp, sp, #N`.
fn parse_sub_sp_bytes(mnemonic: &str, operands: &str) -> Option<u32> {
    if !matches!(mnemonic, "sub" | "sub.w" | "subw") || !operands.starts_with("sp,") {
        return None;
    }
    let (_, immediate) = operands.rsplit_once('#')?;
    let token = immediate.split_ascii_whitespace().next()?;
    parse_immediate_u32(token)
}

/// Parses a decimal or `0x`-prefixed hexadecimal immediate `u32`.
fn parse_immediate_u32(token: &str) -> Option<u32> {
    let hex = match token.strip_prefix("0x") {
        Some(rest) => Some(rest),
        None => token.strip_prefix("0X"),
    };
    if let Some(hex) = hex { u32::from_str_radix(hex, 16).ok() } else { token.parse::<u32>().ok() }
}

/// Extracts the kind and target address of a direct branch or call instruction.
fn parse_branch_target(mnemonic: &str, operands: &str) -> Option<(BranchKind, u32)> {
    let kind = match mnemonic {
        "bl" | "bl.w" => BranchKind::Call,
        "b" | "b.w" | "b.n" => BranchKind::Tail,
        _ => return None,
    };
    let raw_target = operands.split_ascii_whitespace().next()?;
    if raw_target.is_empty() || !raw_target.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let target = u32::from_str_radix(raw_target, 16).ok()?;
    Some((kind, target))
}

/// Parses `WORDS` from a demangled `bittensor_timing::wipe_stack::<WORDS>` symbol name.
fn parse_wipe_stack_words(name: &str) -> Option<u32> {
    let rest = name.strip_prefix(WIPE_STACK_PREFIX)?;
    let digits = rest.strip_suffix('>')?;
    digits.parse::<u32>().ok()
}

/// Collects and validates every `bittensor_timing::wipe_stack::<WORDS>` instantiation in `functions`.
fn collect_instantiations(
    functions: &BTreeMap<u32, Function>,
    global_failures: &mut Vec<String>,
) -> Result<BTreeMap<u32, WipeInstantiation>, RunError> {
    let mut instantiations: BTreeMap<u32, WipeInstantiation> = BTreeMap::new();
    for (&address, function) in functions {
        let Some(words) = parse_wipe_stack_words(&function.name) else { continue };
        let wipe_bytes = words.checked_mul(WORD_BYTES).ok_or(RunError::AddressOverflow)?;
        let calls_wipe_words = function
            .calls
            .iter()
            .filter_map(|target| functions.get(target))
            .any(|callee| callee.name == WIPE_WORDS_SYMBOL);
        let wipe_words_depth = function
            .calls
            .iter()
            .filter_map(|target| functions.get(target))
            .map(|callee| callee.frame_bytes)
            .max()
            .unwrap_or(0);
        let total_depth =
            function.frame_bytes.checked_add(wipe_words_depth).ok_or(RunError::AddressOverflow)?;
        if words == 0_u32 {
            global_failures.push(format!("{}: WORDS must be nonzero", function.name));
        }
        if function.sub_sp_bytes < wipe_bytes {
            global_failures.push(format!(
                "{}: sub sp {} B < requested {} B ({words} words)",
                function.name, function.sub_sp_bytes, wipe_bytes
            ));
        }
        if !calls_wipe_words {
            global_failures.push(format!("{}: does not call {WIPE_WORDS_SYMBOL}", function.name));
        }
        let _: Option<WipeInstantiation> = instantiations.insert(
            address,
            WipeInstantiation {
                address,
                calls_wipe_words,
                sub_sp_bytes: function.sub_sp_bytes,
                total_depth,
                wipe_bytes,
                words,
            },
        );
    }
    Ok(instantiations)
}

/// Verifies every `bittensor_timing::wipe_stack::<WORDS>` instantiation and call site in `functions`.
fn verify_functions(
    functions: &BTreeMap<u32, Function>,
    stack_ceiling: u32,
) -> Result<VerificationReport, RunError> {
    let mut global_failures: Vec<String> = Vec::new();
    let instantiations = collect_instantiations(functions, &mut global_failures)?;
    if instantiations.is_empty() {
        return Err(RunError::NoWipeStackSites);
    }
    let callers_of = build_reverse_graph(functions);
    let mut callee_memo: BTreeMap<u32, u32> = BTreeMap::new();
    let mut ancestor_memo: BTreeMap<u32, u32> = BTreeMap::new();
    let mut sites: Vec<SiteReport> = Vec::new();
    for (&caller_address, caller) in functions {
        for &target in &caller.calls {
            let Some(inst) = instantiations.get(&target) else { continue };
            let site = check_call_site(
                caller_address,
                caller,
                inst,
                functions,
                &instantiations,
                &callers_of,
                stack_ceiling,
                &mut callee_memo,
                &mut ancestor_memo,
            )?;
            sites.push(site);
        }
    }
    if sites.is_empty() {
        return Err(RunError::NoWipeStackSites);
    }
    sites.sort_unstable_by(|left, right| {
        left.caller_name.cmp(&right.caller_name).then_with(|| left.words.cmp(&right.words))
    });
    Ok(VerificationReport { global_failures, instantiations: instantiations.len(), sites })
}

/// Builds a map from each known callee address to the sorted list of its direct callers.
fn build_reverse_graph(functions: &BTreeMap<u32, Function>) -> BTreeMap<u32, Vec<u32>> {
    let mut callers_of: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for (&caller_address, caller) in functions {
        for &callee_address in &caller.calls {
            if functions.contains_key(&callee_address) {
                callers_of.entry(callee_address).or_insert(Vec::new()).push(caller_address);
            }
        }
    }
    callers_of
}

/// Computes the maximum static stack depth of `root` and its non-`wipe_stack` callees.
fn max_subtree_depth(
    root: u32,
    caller_to_skip: u32,
    functions: &BTreeMap<u32, Function>,
    instantiations: &BTreeMap<u32, WipeInstantiation>,
    memo: &mut BTreeMap<u32, u32>,
) -> Result<u32, RunError> {
    if let Some(&cached) = memo.get(&root) {
        return Ok(cached);
    }
    let mut work: Vec<(u32, bool)> = vec![(root, false)];
    let mut active: BTreeSet<u32> = BTreeSet::new();
    let _: bool = active.insert(caller_to_skip);
    // Bound: each function enters and leaves the work stack at most once per DFS.
    while let Some((address, expanded)) = work.pop() {
        if expanded {
            let _: bool = active.remove(&address);
            record_subtree_depth(address, functions, instantiations, memo)?;
        } else if !memo.contains_key(&address) && active.insert(address) {
            work.push((address, true));
            enqueue_callees(address, functions, instantiations, memo, &active, &mut work);
        }
    }
    Ok(memo.get(&root).copied().unwrap_or(0))
}

/// Records the post-order subtree depth of `address` into `memo`.
fn record_subtree_depth(
    address: u32,
    functions: &BTreeMap<u32, Function>,
    instantiations: &BTreeMap<u32, WipeInstantiation>,
    memo: &mut BTreeMap<u32, u32>,
) -> Result<(), RunError> {
    let Some(function) = functions.get(&address) else { return Ok(()) };
    let mut deepest: u32 = 0;
    for &callee in &function.calls {
        if instantiations.contains_key(&callee) {
            continue;
        }
        let child_depth = memo.get(&callee).copied().unwrap_or(0);
        if child_depth > deepest {
            deepest = child_depth;
        }
    }
    let total = function.frame_bytes.checked_add(deepest).ok_or(RunError::AddressOverflow)?;
    let _: Option<u32> = memo.insert(address, total);
    Ok(())
}

/// Pushes unvisited non-`wipe_stack` callees of `address` onto the DFS `work` stack.
fn enqueue_callees(
    address: u32,
    functions: &BTreeMap<u32, Function>,
    instantiations: &BTreeMap<u32, WipeInstantiation>,
    memo: &BTreeMap<u32, u32>,
    active: &BTreeSet<u32>,
    work: &mut Vec<(u32, bool)>,
) {
    let Some(function) = functions.get(&address) else { return };
    for &callee in &function.calls {
        let is_known_callee =
            !instantiations.contains_key(&callee) && functions.contains_key(&callee);
        let unvisited = !memo.contains_key(&callee) && !active.contains(&callee);
        if is_known_callee && unvisited {
            work.push((callee, false));
        }
    }
}

/// Computes the maximum static stack depth from any entry root down through `root`'s frame.
fn max_ancestor_depth(
    root: u32,
    functions: &BTreeMap<u32, Function>,
    callers_of: &BTreeMap<u32, Vec<u32>>,
    memo: &mut BTreeMap<u32, u32>,
) -> Result<u32, RunError> {
    if let Some(&cached) = memo.get(&root) {
        return Ok(cached);
    }
    let mut work: Vec<(u32, bool)> = vec![(root, false)];
    let mut active: BTreeSet<u32> = BTreeSet::new();
    // Bound: each function enters and leaves the work stack at most once per DFS.
    while let Some((address, expanded)) = work.pop() {
        if expanded {
            let _: bool = active.remove(&address);
            record_ancestor_depth(address, functions, callers_of, memo)?;
        } else if !memo.contains_key(&address) && active.insert(address) {
            work.push((address, true));
            enqueue_parents(address, functions, callers_of, memo, &active, &mut work);
        }
    }
    Ok(memo.get(&root).copied().unwrap_or(0))
}

/// Records the post-order ancestor depth of `address` into `memo`.
fn record_ancestor_depth(
    address: u32,
    functions: &BTreeMap<u32, Function>,
    callers_of: &BTreeMap<u32, Vec<u32>>,
    memo: &mut BTreeMap<u32, u32>,
) -> Result<(), RunError> {
    let Some(function) = functions.get(&address) else { return Ok(()) };
    let mut deepest_parent: u32 = 0;
    if let Some(parents) = callers_of.get(&address) {
        for &parent in parents {
            let parent_depth = memo.get(&parent).copied().unwrap_or(0);
            if parent_depth > deepest_parent {
                deepest_parent = parent_depth;
            }
        }
    }
    let total =
        function.frame_bytes.checked_add(deepest_parent).ok_or(RunError::AddressOverflow)?;
    let _: Option<u32> = memo.insert(address, total);
    Ok(())
}

/// Pushes unvisited direct callers of `address` onto the reverse-DFS `work` stack.
fn enqueue_parents(
    address: u32,
    functions: &BTreeMap<u32, Function>,
    callers_of: &BTreeMap<u32, Vec<u32>>,
    memo: &BTreeMap<u32, u32>,
    active: &BTreeSet<u32>,
    work: &mut Vec<(u32, bool)>,
) {
    let Some(parents) = callers_of.get(&address) else { return };
    for &parent in parents {
        if functions.contains_key(&parent)
            && !memo.contains_key(&parent)
            && !active.contains(&parent)
        {
            work.push((parent, false));
        }
    }
}

/// Selects the sufficiency scope for `caller_name` calling `bittensor_timing::wipe_stack::<words>`.
fn callee_scope(caller_name: &str, words: u32) -> CalleeScope {
    if caller_name.starts_with("bittensor_timelock::ibe::decrypt::")
        || caller_name.starts_with("bittensor_timelock::ibe::decrypt_with::")
    {
        CalleeScope::IbeDecrypt
    } else if caller_name.starts_with("bittensor_timelock::ibe::encrypt::")
        || caller_name.starts_with("bittensor_timelock::ibe::encrypt_with::")
    {
        CalleeScope::IbeEncrypt
    } else if words == MUL_ADD_WORDS
        && matches!(
            caller_name,
            "bittensor_crypto::ed25519::sign_into" | "<bittensor_crypto::sr25519::Keypair>::sign"
        )
    {
        CalleeScope::MulAddInlined
    } else if caller_name == "bittensor_crypto::suri::derive_seed_path_into"
        || (words == SURI_SEED_PATH_WORDS
            && matches!(
                caller_name,
                "bt_crypto_ed25519_path_derive" | "bt_crypto_ed25519_seed_from_uri"
            ))
    {
        CalleeScope::SuriSeedPath
    } else {
        CalleeScope::AllCallees
    }
}

/// Checks sufficiency and MSP stack headroom for one `wipe_stack` call site.
#[expect(
    clippy::too_many_arguments,
    reason = "holds the call-site identity and shared graph tables/caches without allocating a wrapper"
)]
fn check_call_site(
    caller_address: u32,
    caller: &Function,
    inst: &WipeInstantiation,
    functions: &BTreeMap<u32, Function>,
    instantiations: &BTreeMap<u32, WipeInstantiation>,
    callers_of: &BTreeMap<u32, Vec<u32>>,
    stack_ceiling: u32,
    callee_memo: &mut BTreeMap<u32, u32>,
    ancestor_memo: &mut BTreeMap<u32, u32>,
) -> Result<SiteReport, RunError> {
    let entry_depth = max_ancestor_depth(caller_address, functions, callers_of, ancestor_memo)?;
    let mut failures: Vec<String> = Vec::new();
    if !inst.calls_wipe_words || inst.sub_sp_bytes < inst.wipe_bytes || inst.words == 0_u32 {
        failures.push(format!("wipe_stack::<{}> instantiation is invalid", inst.words));
    }
    if caller.tail_branches.contains(&inst.address) {
        failures.push(format!(
            "tail-call branch to wipe_stack::<{}> pops caller frame before wiping",
            inst.words
        ));
    }

    let callee_depth = check_sufficiency(
        caller_address,
        caller,
        inst,
        functions,
        instantiations,
        callee_memo,
        &mut failures,
    )?;

    let local_peak =
        caller.frame_bytes.checked_add(inst.total_depth).ok_or(RunError::AddressOverflow)?;
    if local_peak > stack_ceiling {
        failures.push(format!(
            "caller_frame ({}) + wipe_total ({}) = {} B > stack ceiling {} B",
            caller.frame_bytes, inst.total_depth, local_peak, stack_ceiling
        ));
    }
    let entry_peak = entry_depth.checked_add(inst.total_depth).ok_or(RunError::AddressOverflow)?;
    if entry_peak > stack_ceiling {
        failures.push(format!(
            "entry_depth ({}) + wipe_total ({}) = {} B > stack ceiling {} B",
            entry_depth, inst.total_depth, entry_peak, stack_ceiling
        ));
    }

    Ok(SiteReport {
        callee_depth,
        caller_frame: caller.frame_bytes,
        caller_name: caller.name.clone(),
        entry_depth,
        failures,
        wipe_bytes: inst.wipe_bytes,
        wipe_total: inst.total_depth,
        words: inst.words,
    })
}

/// Evaluates the sufficiency invariant for one call site and returns the measured callee depth.
fn check_sufficiency(
    caller_address: u32,
    caller: &Function,
    inst: &WipeInstantiation,
    functions: &BTreeMap<u32, Function>,
    instantiations: &BTreeMap<u32, WipeInstantiation>,
    callee_memo: &mut BTreeMap<u32, u32>,
    failures: &mut Vec<String>,
) -> Result<u32, RunError> {
    let scope = callee_scope(&caller.name, inst.words);
    match scope {
        CalleeScope::AllCallees => {
            let max_depth = max_direct_callee_depth(
                caller_address,
                caller,
                functions,
                instantiations,
                callee_memo,
                |_| true,
            )?;
            if max_depth > inst.wipe_bytes {
                failures.push(format!(
                    "max callee depth {} B > wipe_stack::<{}> ({} B)",
                    max_depth, inst.words, inst.wipe_bytes
                ));
            }
            Ok(max_depth)
        }
        CalleeScope::IbeDecrypt => check_required_callee(
            caller_address,
            caller,
            inst,
            functions,
            instantiations,
            callee_memo,
            "bittensor_timelock::ibe::open_verified::",
            inst.wipe_bytes,
            failures,
        ),
        CalleeScope::IbeEncrypt => check_ibe_encrypt_sufficiency(
            caller_address,
            caller,
            inst,
            functions,
            instantiations,
            callee_memo,
            failures,
        ),
        CalleeScope::MulAddInlined => check_required_callee(
            caller_address,
            caller,
            inst,
            functions,
            instantiations,
            callee_memo,
            "<bittensor_crypto::curve25519::scalar::CanonicalScalar>::mul_add_reduced_into",
            inst.total_depth,
            failures,
        ),
        CalleeScope::SuriSeedPath => {
            if inst.wipe_bytes < SURI_SEED_PATH_RESIDUE_BYTES {
                failures.push(format!(
                    "wipe_stack::<{}> ({} B) < documented seed residue {} B",
                    inst.words, inst.wipe_bytes, SURI_SEED_PATH_RESIDUE_BYTES
                ));
            }
            Ok(SURI_SEED_PATH_RESIDUE_BYTES)
        }
    }
}

/// Checks that `bittensor_timelock::ibe::encrypt` covers its documented residue, `finish_header`'s frame,
/// and `write_ciphertext`.
fn check_ibe_encrypt_sufficiency(
    caller_address: u32,
    caller: &Function,
    inst: &WipeInstantiation,
    functions: &BTreeMap<u32, Function>,
    instantiations: &BTreeMap<u32, WipeInstantiation>,
    callee_memo: &mut BTreeMap<u32, u32>,
    failures: &mut Vec<String>,
) -> Result<u32, RunError> {
    if inst.wipe_bytes < IBE_ENCRYPT_RESIDUE_BYTES {
        failures.push(format!(
            "wipe_stack::<{}> ({} B) < documented pairing/GHASH residue {} B",
            inst.words, inst.wipe_bytes, IBE_ENCRYPT_RESIDUE_BYTES
        ));
    }
    let finish_frame = caller
        .calls
        .iter()
        .filter_map(|target| functions.get(target))
        .filter(|callee| callee.name.starts_with("bittensor_timelock::ibe::finish_header::"))
        .map(|callee| callee.frame_bytes)
        .max();
    match finish_frame {
        Some(frame) if frame > inst.wipe_bytes => failures.push(format!(
            "finish_header frame {} B > wipe_stack::<{}> ({} B)",
            frame, inst.words, inst.wipe_bytes
        )),
        Some(_) => {}
        None => {
            failures.push(String::from(
                "missing expected callee bittensor_timelock::ibe::finish_header",
            ));
        }
    }
    let write_depth = check_required_callee(
        caller_address,
        caller,
        inst,
        functions,
        instantiations,
        callee_memo,
        "bittensor_timelock::ibe::write_ciphertext::",
        inst.wipe_bytes,
        failures,
    )?;
    Ok(IBE_ENCRYPT_RESIDUE_BYTES.max(finish_frame.unwrap_or(0)).max(write_depth))
}

/// Checks that at least one direct callee matching `prefix` exists and fits within `limit`.
#[expect(
    clippy::too_many_arguments,
    reason = "shares the caller, wipe instantiation, graph tables and failure accumulator"
)]
fn check_required_callee(
    caller_address: u32,
    caller: &Function,
    inst: &WipeInstantiation,
    functions: &BTreeMap<u32, Function>,
    instantiations: &BTreeMap<u32, WipeInstantiation>,
    callee_memo: &mut BTreeMap<u32, u32>,
    prefix: &str,
    limit: u32,
    failures: &mut Vec<String>,
) -> Result<u32, RunError> {
    let mut matched = false;
    let mut deepest: u32 = 0;
    for &callee_address in &caller.calls {
        if instantiations.contains_key(&callee_address) {
            continue;
        }
        let Some(callee) = functions.get(&callee_address) else { continue };
        if !callee.name.starts_with(prefix) {
            continue;
        }
        matched = true;
        let depth = max_subtree_depth(
            callee_address,
            caller_address,
            functions,
            instantiations,
            callee_memo,
        )?;
        if depth > deepest {
            deepest = depth;
        }
    }
    if !matched {
        failures.push(format!("missing expected secret callee matching {prefix}"));
    } else if deepest > limit {
        failures.push(format!(
            "secret callee {prefix} depth {} B > wipe_stack::<{}> limit {} B",
            deepest, inst.words, limit
        ));
    }
    Ok(deepest)
}

/// Returns the deepest non-`wipe_stack` direct callee of `caller` matching `predicate`.
fn max_direct_callee_depth<P: Fn(&Function) -> bool>(
    caller_address: u32,
    caller: &Function,
    functions: &BTreeMap<u32, Function>,
    instantiations: &BTreeMap<u32, WipeInstantiation>,
    callee_memo: &mut BTreeMap<u32, u32>,
    predicate: P,
) -> Result<u32, RunError> {
    let mut deepest: u32 = 0;
    for &callee_address in &caller.calls {
        if instantiations.contains_key(&callee_address) {
            continue;
        }
        let Some(callee) = functions.get(&callee_address) else { continue };
        if !predicate(callee) {
            continue;
        }
        let depth = max_subtree_depth(
            callee_address,
            caller_address,
            functions,
            instantiations,
            callee_memo,
        )?;
        if depth > deepest {
            deepest = depth;
        }
    }
    Ok(deepest)
}

/// Writes the deterministic per-site report and summary line to `output`.
fn write_report<W: std::io::Write>(
    report: &VerificationReport,
    stack_ceiling: u32,
    output: &mut W,
) -> Result<(), RunError> {
    for failure in &report.global_failures {
        writeln!(output, "wipe-stack: FAIL: {failure}").map_err(RunError::Output)?;
    }
    for site in &report.sites {
        // reason: bounded by the validated stack ceiling check above.
        let entry_peak = site.entry_depth.saturating_add(site.wipe_total);
        if site.failures.is_empty() {
            writeln!(
                output,
                "wipe-stack: {} -> wipe_stack::<{}> (wipe={} B, wipe_total={} B, caller_frame={} B, entry_peak={} B, callee={} B, ceiling={} B) [ok]",
                site.caller_name,
                site.words,
                site.wipe_bytes,
                site.wipe_total,
                site.caller_frame,
                entry_peak,
                site.callee_depth,
                stack_ceiling
            )
            .map_err(RunError::Output)?;
        } else {
            writeln!(
                output,
                "wipe-stack: {} -> wipe_stack::<{}> (wipe={} B, wipe_total={} B, caller_frame={} B, entry_peak={} B, callee={} B, ceiling={} B) [FAIL: {}]",
                site.caller_name,
                site.words,
                site.wipe_bytes,
                site.wipe_total,
                site.caller_frame,
                entry_peak,
                site.callee_depth,
                stack_ceiling,
                site.failures.join("; ")
            )
            .map_err(RunError::Output)?;
        }
    }
    writeln!(
        output,
        "wipe-stack: {} call sites checked across {} instantiations, {} failures",
        report.sites.len(),
        report.instantiations,
        report.failure_count()
    )
    .map_err(RunError::Output)?;
    output.flush().map_err(RunError::Output)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds command-line arguments from slices.
    fn arguments(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    #[test]
    fn check_wipe_stack_arguments_parse_defaults_and_custom_ceiling() {
        let default_raw = arguments(&["--objdump", "arm-none-eabi-objdump", "--elf=m33.elf"]);
        let default_parsed = CheckWipeStackArguments::parse(&default_raw).unwrap();
        assert_eq!(default_parsed.objdump, OsStr::new("arm-none-eabi-objdump"));
        assert_eq!(default_parsed.elf, Path::new("m33.elf"));
        assert_eq!(default_parsed.stack_ceiling, DEFAULT_STACK_CEILING);

        let custom_raw =
            arguments(&["--objdump=objdump", "--elf", "a.elf", "--stack-ceiling", "16384"]);
        let custom_parsed = CheckWipeStackArguments::parse(&custom_raw).unwrap();
        assert_eq!(custom_parsed.stack_ceiling, 16_384);
    }

    #[test]
    fn check_wipe_stack_arguments_reject_invalid_and_missing_options() {
        assert_eq!(
            CheckWipeStackArguments::parse(&arguments(&["--elf", "a.elf"])),
            Err(ArgumentsError::MissingOption { name: "--objdump" })
        );
        assert_eq!(
            CheckWipeStackArguments::parse(&arguments(&["--objdump", "od"])),
            Err(ArgumentsError::MissingOption { name: "--elf" })
        );
        assert_eq!(
            CheckWipeStackArguments::parse(&arguments(&[
                "--objdump",
                "od",
                "--elf",
                "a.elf",
                "--stack-ceiling",
                "0",
            ])),
            Err(ArgumentsError::InvalidStackCeiling { position: 6 })
        );
        assert_eq!(
            CheckWipeStackArguments::parse(&arguments(&[
                "--objdump",
                "od",
                "--elf",
                "a.elf",
                "--stack-ceiling=abc",
            ])),
            Err(ArgumentsError::InvalidStackCeiling { position: 6 })
        );
        assert_eq!(
            CheckWipeStackArguments::parse(&arguments(&[
                "--objdump",
                "od",
                "--elf",
                "a.elf",
                "--elf",
                "b.elf",
            ])),
            Err(ArgumentsError::DuplicateOption { position: 6 })
        );
    }

    #[test]
    fn parse_disassembly_accounts_for_all_thumb2_stack_decrements_and_calls() {
        let sample = concat!(
            "00001000 <outer_export>:\n",
            "    1000:\tb5f0      \tpush\t{r4, r5, r6, r7, lr}\n",
            "    1002:\ted2d 8b04 \tvpush\t{d8-d11}\n",
            "    1006:\te92d 0f00 \tstmdb\tsp!, {r8, r9, sl, fp}\n",
            "    100a:\tf84d 8d04 \tstr.w\tr8, [sp, #-4]!\n",
            "    100e:\tf5ad 6d80 \tsub.w\tsp, sp, #1024\t@ 0x400\n",
            "    1012:\tb084      \tsub\tsp, #16\n",
            "    1014:\tf000 f800 \tbl\t2000 <secret_op>\n",
            "    1018:\tb004      \tadd\tsp, #16\n",
            "    101a:\tbdf0      \tpop\t{r4, r5, r6, r7, pc}\n\n",
            "00002000 <secret_op>:\n",
            "    2000:\tb580      \tpush\t{r7, lr}\n",
            "    2002:\tb088      \tsub\tsp, #32\n",
            "    2004:\tf000 f800 \tbl\t3000 <secret_leaf>\n",
            "    2008:\tf000 f800 \tbl\t4000 <bittensor_timing::wipe_stack::<128>>\n",
            "    200c:\tb008      \tadd\tsp, #32\n",
            "    200e:\tbd80      \tpop\t{r7, pc}\n\n",
            "00003000 <secret_leaf>:\n",
            "    3000:\tb5f0      \tpush\t{r4, r5, r6, r7, lr}\n",
            "    3002:\tf5ad 7d80 \tsub.w\tsp, sp, #256\n",
            "    3006:\tbdf0      \tpop\t{r4, r5, r6, r7, pc}\n\n",
            "00004000 <bittensor_timing::wipe_stack::<128>>:\n",
            "    4000:\tb580      \tpush\t{r7, lr}\n",
            "    4002:\tf5ad 7d00 \tsub.w\tsp, sp, #512\t@ 0x200\n",
            "    4006:\tf000 f800 \tbl\t5000 <bittensor_timing::wipe_words>\n",
            "    400a:\tf50d 7d00 \tadd.w\tsp, sp, #512\n",
            "    400e:\tbd80      \tpop\t{r7, pc}\n\n",
            "00005000 <bittensor_timing::wipe_words>:\n",
            "    5000:\tb580      \tpush\t{r7, lr}\n",
            "    5002:\tbd80      \tpop\t{r7, pc}\n",
        );
        let functions = parse_disassembly(sample).unwrap();
        let outer = &functions[&0x1000];
        // push(20) + vpush(32) + stmdb(16) + str.w(4) = 72; sub(1024 + 16) = 1040; total = 1112.
        assert_eq!(outer.push_bytes, 72);
        assert_eq!(outer.sub_sp_bytes, 1040);
        assert_eq!(outer.frame_bytes, 1112);

        let report = verify_functions(&functions, DEFAULT_STACK_CEILING).unwrap();
        assert_eq!(report.instantiations, 1);
        assert_eq!(report.failure_count(), 0);
        assert_eq!(report.sites.len(), 1);
        let site = report.sites.first().unwrap();
        assert_eq!(site.caller_name, "secret_op");
        assert_eq!(site.words, 128);
        assert_eq!(site.wipe_bytes, 512);
        assert_eq!(site.wipe_total, 528);
        assert_eq!(site.caller_frame, 40);
        assert_eq!(site.entry_depth, 1152);
        assert_eq!(site.callee_depth, 276);
    }

    #[test]
    fn verify_functions_rejects_tail_call_branch_to_wipe_stack() {
        let sample = concat!(
            "00001000 <secret_op>:\n",
            "    1000:\tb580      \tpush\t{r7, lr}\n",
            "    1002:\tf000 f800 \tbl\t2000 <secret_leaf>\n",
            "    1006:\te8bd 4080 \tldmia.w\tsp!, {r7, lr}\n",
            "    100a:\tf000 b800 \tb.w\t3000 <bittensor_timing::wipe_stack::<64>>\n\n",
            "00002000 <secret_leaf>:\n",
            "    2000:\tb580      \tpush\t{r7, lr}\n",
            "    2002:\tb08e      \tsub\tsp, #56\n",
            "    2004:\tb00e      \tadd\tsp, #56\n",
            "    2006:\te8bd 4080 \tldmia.w\tsp!, {r7, lr}\n",
            "    200a:\tf000 b800 \tb.w\t5000 <tail_helper>\n\n",
            "00003000 <bittensor_timing::wipe_stack::<64>>:\n",
            "    3000:\tb580      \tpush\t{r7, lr}\n",
            "    3002:\tf5ad 7d80 \tsub.w\tsp, sp, #256\n",
            "    3006:\tf000 f800 \tbl\t4000 <bittensor_timing::wipe_words>\n",
            "    300a:\tbd80      \tpop\t{r7, pc}\n\n",
            "00004000 <bittensor_timing::wipe_words>:\n",
            "    4000:\tb580      \tpush\t{r7, lr}\n",
            "    4002:\tbd80      \tpop\t{r7, pc}\n\n",
            "00005000 <tail_helper>:\n",
            "    5000:\tb580      \tpush\t{r7, lr}\n",
            "    5002:\tb086      \tsub\tsp, #24\n",
            "    5004:\tb006      \tadd\tsp, #24\n",
            "    5006:\tbd80      \tpop\t{r7, pc}\n",
        );
        let functions = parse_disassembly(sample).unwrap();
        let report = verify_functions(&functions, DEFAULT_STACK_CEILING).unwrap();
        assert_eq!(report.failure_count(), 1);
        let site = report.sites.first().unwrap();
        // secret_leaf(64) + tail_helper(32) = 96 B, proving non-wipe_stack tail-calls are tracked.
        assert_eq!(site.callee_depth, 96);
        assert_eq!(
            site.failures,
            vec![String::from(
                "tail-call branch to wipe_stack::<64> pops caller frame before wiping"
            )]
        );
    }

    #[test]
    fn verify_functions_detects_insufficient_wipe_depth() {
        let sample = concat!(
            "00001000 <secret_op>:\n",
            "    1000:\tb580      \tpush\t{r7, lr}\n",
            "    1002:\tf000 f800 \tbl\t2000 <deep_callee>\n",
            "    1006:\tf000 f800 \tbl\t3000 <bittensor_timing::wipe_stack::<64>>\n",
            "    100a:\tbd80      \tpop\t{r7, pc}\n\n",
            "00002000 <deep_callee>:\n",
            "    2000:\tb580      \tpush\t{r7, lr}\n",
            "    2002:\tf5ad 7d80 \tsub.w\tsp, sp, #256\n",
            "    2006:\tbd80      \tpop\t{r7, pc}\n\n",
            "00003000 <bittensor_timing::wipe_stack::<64>>:\n",
            "    3000:\tb580      \tpush\t{r7, lr}\n",
            "    3002:\tf5ad 7d80 \tsub.w\tsp, sp, #256\n",
            "    3006:\tf000 f800 \tbl\t4000 <bittensor_timing::wipe_words>\n",
            "    300a:\tbd80      \tpop\t{r7, pc}\n\n",
            "00004000 <bittensor_timing::wipe_words>:\n",
            "    4000:\tb580      \tpush\t{r7, lr}\n",
            "    4002:\tbd80      \tpop\t{r7, pc}\n",
        );
        let functions = parse_disassembly(sample).unwrap();
        let report = verify_functions(&functions, DEFAULT_STACK_CEILING).unwrap();
        assert_eq!(report.failure_count(), 1);
        let site = report.sites.first().unwrap();
        assert_eq!(site.callee_depth, 264);
        assert_eq!(site.wipe_bytes, 256);
        assert_eq!(
            site.failures,
            vec![String::from("max callee depth 264 B > wipe_stack::<64> (256 B)")]
        );
    }

    #[test]
    fn verify_functions_enforces_stack_ceiling_on_both_sides_of_the_limit() {
        let sample = concat!(
            "00001000 <entry_root>:\n",
            "    1000:\tb580      \tpush\t{r7, lr}\n",
            "    1002:\tf5ad 6d80 \tsub.w\tsp, sp, #1024\n",
            "    1006:\tf000 f800 \tbl\t2000 <secret_op>\n",
            "    100a:\tbd80      \tpop\t{r7, pc}\n\n",
            "00002000 <secret_op>:\n",
            "    2000:\tb580      \tpush\t{r7, lr}\n",
            "    2002:\tb088      \tsub\tsp, #32\n",
            "    2004:\tf000 f800 \tbl\t3000 <bittensor_timing::wipe_stack::<100>>\n",
            "    2008:\tbd80      \tpop\t{r7, pc}\n\n",
            "00003000 <bittensor_timing::wipe_stack::<100>>:\n",
            "    3000:\tb580      \tpush\t{r7, lr}\n",
            "    3002:\tf5ad 7dc8 \tsub.w\tsp, sp, #400\n",
            "    3006:\tf000 f800 \tbl\t4000 <bittensor_timing::wipe_words>\n",
            "    300a:\tbd80      \tpop\t{r7, pc}\n\n",
            "00004000 <bittensor_timing::wipe_words>:\n",
            "    4000:\tb580      \tpush\t{r7, lr}\n",
            "    4002:\tbd80      \tpop\t{r7, pc}\n",
        );
        let functions = parse_disassembly(sample).unwrap();
        // entry_root(1032) + secret_op(40) + wipe_stack(408) + wipe_words(8) = 1488 B.
        let at_limit = verify_functions(&functions, 1_488).unwrap();
        assert_eq!(at_limit.failure_count(), 0);

        let below_limit = verify_functions(&functions, 1_487).unwrap();
        assert_eq!(below_limit.failure_count(), 1);
        let site = below_limit.sites.first().unwrap();
        assert_eq!(
            site.failures,
            vec![String::from(
                "entry_depth (1072) + wipe_total (416) = 1488 B > stack ceiling 1487 B"
            )]
        );
    }

    #[test]
    fn verify_functions_detects_missing_wipe_words_or_underallocated_wipe_stack() {
        let sample = concat!(
            "00001000 <secret_op>:\n",
            "    1000:\tb580      \tpush\t{r7, lr}\n",
            "    1002:\tf000 f800 \tbl\t2000 <bittensor_timing::wipe_stack::<100>>\n",
            "    1006:\tbd80      \tpop\t{r7, pc}\n\n",
            "00002000 <bittensor_timing::wipe_stack::<100>>:\n",
            "    2000:\tb580      \tpush\t{r7, lr}\n",
            "    2002:\tb084      \tsub\tsp, #16\n",
            "    2004:\tbd80      \tpop\t{r7, pc}\n",
        );
        let functions = parse_disassembly(sample).unwrap();
        let report = verify_functions(&functions, DEFAULT_STACK_CEILING).unwrap();
        assert_eq!(report.global_failures.len(), 2);
        assert_eq!(report.sites.first().unwrap().failures.len(), 1);
    }

    #[test]
    fn verify_functions_checks_ibe_decrypt_secret_subtree_and_ignores_public_verify() {
        let sample = concat!(
            "00001000 <bittensor_timelock::ibe::decrypt::<bittensor_timelock::ibe::DecryptScratch>>:\n",
            "    1000:\tb580      \tpush\t{r7, lr}\n",
            "    1002:\tf000 f800 \tbl\t2000 <bittensor_timelock::ibe::verify_pulse>\n",
            "    1006:\tf000 f800 \tbl\t3000 <bittensor_timelock::ibe::open_verified::<bittensor_timelock::ibe::DecryptScratch>>\n",
            "    100a:\tf000 f800 \tbl\t4000 <bittensor_timing::wipe_stack::<700>>\n",
            "    100e:\tbd80      \tpop\t{r7, pc}\n\n",
            "00002000 <bittensor_timelock::ibe::verify_pulse>:\n",
            "    2000:\tb580      \tpush\t{r7, lr}\n",
            "    2002:\tf5ad 5d80 \tsub.w\tsp, sp, #4096\n",
            "    2006:\tbd80      \tpop\t{r7, pc}\n\n",
            "00003000 <bittensor_timelock::ibe::open_verified::<bittensor_timelock::ibe::DecryptScratch>>:\n",
            "    3000:\tb580      \tpush\t{r7, lr}\n",
            "    3002:\tf5ad 6d80 \tsub.w\tsp, sp, #2048\n",
            "    3006:\tbd80      \tpop\t{r7, pc}\n\n",
            "00004000 <bittensor_timing::wipe_stack::<700>>:\n",
            "    4000:\tb580      \tpush\t{r7, lr}\n",
            "    4002:\tf5ad 6daf \tsub.w\tsp, sp, #2800\n",
            "    4006:\tf000 f800 \tbl\t5000 <bittensor_timing::wipe_words>\n",
            "    400a:\tbd80      \tpop\t{r7, pc}\n\n",
            "00005000 <bittensor_timing::wipe_words>:\n",
            "    5000:\tb580      \tpush\t{r7, lr}\n",
            "    5002:\tbd80      \tpop\t{r7, pc}\n",
        );
        let functions = parse_disassembly(sample).unwrap();
        let report = verify_functions(&functions, DEFAULT_STACK_CEILING).unwrap();
        assert_eq!(report.failure_count(), 0);
        assert_eq!(report.sites.first().unwrap().callee_depth, 2056);
    }

    #[test]
    fn verify_functions_rejects_empty_elf_without_wipe_stack_sites() {
        let sample = "00001000 <only_fn>:\n    1000:\tb580\tpush\t{r7, lr}\n";
        let functions = parse_disassembly(sample).unwrap();
        assert!(matches!(
            verify_functions(&functions, DEFAULT_STACK_CEILING),
            Err(RunError::NoWipeStackSites)
        ));
    }

    #[test]
    fn write_report_formats_passing_and_failing_summaries() {
        let report = VerificationReport {
            global_failures: Vec::new(),
            instantiations: 1,
            sites: vec![SiteReport {
                callee_depth: 728,
                caller_frame: 40,
                caller_name: String::from("bittensor_timelock::aes_gcm::open"),
                entry_depth: 120,
                failures: Vec::new(),
                wipe_bytes: 1_024,
                wipe_total: 1_040,
                words: 256,
            }],
        };
        let mut sink: Vec<u8> = Vec::new();
        write_report(&report, DEFAULT_STACK_CEILING, &mut sink).unwrap();
        let rendered = String::from_utf8(sink).unwrap();
        assert!(rendered.contains("bittensor_timelock::aes_gcm::open -> wipe_stack::<256>"));
        assert!(rendered.contains("[ok]"));
        assert!(rendered.contains("1 call sites checked across 1 instantiations, 0 failures"));
    }
}
