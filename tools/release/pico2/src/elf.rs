//! Checks a Pico 2 firmware ELF with the pinned GNU Arm tools.
//!
//! The tools are `readelf`, `nm` and `objcopy` of the toolchain directory
//! the caller names. Their output is ASCII text, split into lines at line
//! feeds and into fields at ASCII whitespace.

use core::str;
use std::ffi::OsStr;
use std::io;
use std::path::Path;

use crate::tool::{self, Digest, DigestError, Step, ToolError};

/// First address of the XIP flash.
pub(crate) const FLASH_START: i128 = 0x1000_0000;

/// First address after the 4 MiB XIP flash.
pub(crate) const FLASH_END: i128 = 0x1040_0000;

/// First address of the SRAM.
pub(crate) const SRAM_START: i128 = 0x2000_0000;

/// First address after the SRAM.
pub(crate) const SRAM_END: i128 = 0x2008_2000;

/// The ELF reader of the toolchain.
const READELF: &str = "arm-none-eabi-readelf";

/// The symbol lister of the toolchain.
const NM: &str = "arm-none-eabi-nm";

/// The object copier of the toolchain.
const OBJCOPY: &str = "arm-none-eabi-objcopy";

/// Name of the section that holds the build and source digests.
const IDENTITY_SECTION: &str = ".bittensor_metal_identity";

/// Where `objcopy` writes the identity section: the pipe to this program.
const IDENTITY_TARGET: &str = ".bittensor_metal_identity=/dev/stdout";

/// Where `objcopy` writes the copy of the ELF it is made to produce.
const DISCARDED_COPY: &str = "/dev/null";

/// Radix of the addresses and sizes the tools print.
const HEX_RADIX: u32 = 16;

/// Lines `readelf -hW` prints for an ELF the Pico 2 runs.
const HEADER_LINES: [&str; 5] = [
    "Class:                             ELF32",
    "Data:                              2's complement, little endian",
    "Type:                              EXEC",
    "Machine:                           ARM",
    "Version5 EABI, soft-float ABI",
];

/// Attributes `readelf -AW` prints for code built for the Cortex-M33.
const ATTRIBUTE_LINES: [&str; 4] = [
    "Tag_CPU_arch: v8-M.mainline",
    "Tag_CPU_arch_profile: Microcontroller",
    "Tag_FP_arch: FPv5/FP-D16 for ARMv8",
    "Tag_DSP_extension: Allowed",
];

/// The attribute of the hard-float argument ABI.
const HARD_FLOAT_ATTRIBUTE: &str = "Tag_ABI_VFP_args: VFP registers";

/// Sections every firmware has.
const REQUIRED_SECTIONS: [&str; 5] = [".text", ".data", ".bss", ".stack_dummy", IDENTITY_SECTION];

/// Sections of a hosted, dynamically linked program.
const HOSTED_SECTIONS: [&str; 5] = [".interp", ".dynamic", ".dynsym", ".plt", ".got.plt"];

/// Sections left out of the static storage: the heap and the stacks.
const UNCOUNTED_SECTIONS: [&str; 3] = [".heap", ".stack1_dummy", ".stack_dummy"];

/// What `readelf -dW` prints for an ELF without a dynamic section.
const NO_DYNAMIC_SECTION: &str = "There is no dynamic section";

/// Fields of a program header line before its flags.
const PROGRAM_HEADER_FLAGS_START: usize = 6;

/// Fields of a program header line before its flags, and its last field,
/// the alignment.
const PROGRAM_HEADER_OTHER_FIELDS: usize = PROGRAM_HEADER_FLAGS_START + 1;

/// Fewest fields of a program header line with flags.
const PROGRAM_HEADER_FIELDS: usize = 8;

/// Symbols of the Pico 2 memory map, in the order of [`MemoryMap`].
const MEMORY_MAP_SYMBOLS: [&str; 6] = [
    "__flash_binary_start",
    "__flash_binary_end",
    "__HeapLimit",
    "__StackLimit",
    "__StackBottom",
    "__StackTop",
];

/// Reasons a firmware ELF is rejected.
#[derive(Debug)]
pub(crate) enum ElfError {
    /// The flash image does not start at the XIP flash.
    FlashStartMismatch,
    /// The flash image ends past the Pico 2 flash.
    FlashTooLarge,
    /// The identity section holds a byte outside ASCII.
    InvalidIdentityEncoding,
    /// The heap or the stack lies outside the RP2350 SRAM, or out of order.
    InvalidMemoryMap,
    /// An allocated section lies outside the Pico 2 flash and SRAM.
    InvalidSectionPlacement,
    /// A tool printed text that is not UTF-8.
    InvalidToolEncoding,
    /// The identity section does not hold two digests.
    MalformedIdentity,
    /// An attribute of the Cortex-M33 is absent.
    MissingAttribute {
        /// The attribute line `readelf -AW` prints.
        attribute: &'static str,
    },
    /// A line of the ELF header is absent.
    MissingHeaderLine {
        /// The line `readelf -hW` prints.
        line: &'static str,
    },
    /// A memory-map boundary symbol is absent.
    MissingMemoryMap,
    /// A required section is absent.
    MissingSection {
        /// Name of the section.
        name: &'static str,
    },
    /// The ELF declares no stack.
    MissingStackDeclaration,
    /// The source file cannot be digested.
    SourceDigest(DigestError),
    /// The source digest of the identity differs from the digest of the
    /// source file.
    SourceMismatch,
    /// The flash image or the static storage exceeds the Pico 2 memory.
    StorageTooLarge,
    /// A symbol address does not fit in 128 bits.
    SymbolTooLarge,
    /// A tool did not run to success.
    Tool(ToolError),
    /// The ELF has a dynamic section.
    UnexpectedDynamicSection,
    /// The stack is executable.
    UnexpectedExecutableStack,
    /// The ELF uses the hard-float argument ABI.
    UnexpectedHardFloat,
    /// A section of a hosted program is present.
    UnexpectedSection {
        /// Name of the section.
        name: &'static str,
    },
    /// The ELF has undefined or imported symbols.
    UnexpectedSymbols,
    /// A loaded segment is both writable and executable.
    UnexpectedWritableExecutable,
}

/// Writes the reason for this failure and any cause.
pub(crate) fn describe<W: io::Write>(failure: &ElfError, diagnostics: &mut W) -> io::Result<()> {
    match failure {
        ElfError::FlashStartMismatch => {
            diagnostics.write_all(b"ELF flash image does not start at XIP flash")
        }
        ElfError::FlashTooLarge => {
            diagnostics.write_all(b"ELF flash image exceeds the Pico 2 flash")
        }
        ElfError::InvalidIdentityEncoding => {
            diagnostics.write_all(b"ELF build identity is not ASCII")
        }
        ElfError::InvalidMemoryMap => {
            diagnostics.write_all(b"ELF heap or stack exceeds the RP2350 SRAM map")
        }
        ElfError::InvalidSectionPlacement => {
            diagnostics.write_all(b"an allocated ELF section lies outside Pico 2 flash and SRAM")
        }
        ElfError::InvalidToolEncoding => {
            diagnostics.write_all(b"a tool printed text that is not UTF-8")
        }
        ElfError::MalformedIdentity => {
            diagnostics.write_all(b"ELF identity does not contain build and source digests")
        }
        ElfError::MissingAttribute { attribute } => {
            write!(diagnostics, "ELF attributes lack {attribute}")
        }
        ElfError::MissingHeaderLine { line } => write!(diagnostics, "ELF header lacks {line}"),
        ElfError::MissingMemoryMap => {
            diagnostics.write_all(b"ELF lacks Pico 2 memory-map boundary symbols")
        }
        ElfError::MissingSection { name } => {
            write!(diagnostics, "ELF lacks required section {name}")
        }
        ElfError::MissingStackDeclaration => {
            diagnostics.write_all(b"ELF lacks a GNU stack declaration")
        }
        ElfError::SourceDigest(source) => {
            diagnostics.write_all(b"cannot digest the firmware source: ")?;
            tool::describe_digest(source, diagnostics)
        }
        ElfError::SourceMismatch => {
            diagnostics.write_all(b"ELF identity does not match its source")
        }
        ElfError::StorageTooLarge => diagnostics.write_all(b"ELF size exceeds Pico 2 memory"),
        ElfError::SymbolTooLarge => {
            diagnostics.write_all(b"ELF symbol address does not fit in 128 bits")
        }
        ElfError::Tool(source) => {
            diagnostics.write_all(b"cannot inspect the ELF: ")?;
            tool::describe(source, diagnostics)
        }
        ElfError::UnexpectedDynamicSection => {
            diagnostics.write_all(b"ELF contains dynamic imports")
        }
        ElfError::UnexpectedExecutableStack => {
            diagnostics.write_all(b"ELF requests an executable stack")
        }
        ElfError::UnexpectedHardFloat => {
            diagnostics.write_all(b"ELF uses the hard-float argument ABI")
        }
        ElfError::UnexpectedSection { name } => {
            write!(diagnostics, "ELF contains hosted section {name}")
        }
        ElfError::UnexpectedSymbols => {
            diagnostics.write_all(b"ELF has undefined or imported symbols")
        }
        ElfError::UnexpectedWritableExecutable => {
            diagnostics.write_all(b"ELF contains a writable executable segment")
        }
    }
}

/// What the checks of a firmware ELF established.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CheckedElf {
    /// The build digest of the identity section.
    pub build_id: Digest,
    /// The sizes of the firmware.
    pub sizes: Sizes,
    /// The SHA-256 digest of the source file, which the identity names.
    pub source_sha256: Digest,
}

/// The sizes of a firmware.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Sizes {
    /// The flash image, from its start to its end, in bytes.
    pub linked: i128,
    /// The stack reservation, from its bottom to its top, in bytes.
    pub stack_reserved: i128,
    /// The allocated SRAM sections, the heap and the stacks left out, in
    /// bytes.
    pub static_storage: i128,
}

/// The addresses of the memory-map boundary symbols.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MemoryMap {
    /// `__flash_binary_end`.
    flash_end: i128,
    /// `__flash_binary_start`.
    flash_start: i128,
    /// `__HeapLimit`.
    heap_limit: i128,
    /// `__StackBottom`.
    stack_bottom: i128,
    /// `__StackLimit`.
    stack_limit: i128,
    /// `__StackTop`.
    stack_top: i128,
}

/// One line of the section table of `readelf -SW`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Section<'text> {
    /// The address of the section.
    address: i128,
    /// The flag letters, such as `WA`.
    flags: &'text str,
    /// The name of the section.
    name: &'text str,
    /// The size of the section in bytes.
    size: i128,
}

/// The tools and the ELF they read.
#[derive(Clone, Copy)]
struct Tools<'call> {
    /// The ELF.
    elf: &'call Path,
    /// The directory of the tools.
    toolchain: &'call Path,
}

impl Tools<'_> {
    /// Runs the tool `name` with `option` and the ELF, as `step`, and returns
    /// its output.
    fn run(&self, name: &str, option: &str, step: Step) -> Result<Vec<u8>, ElfError> {
        let arguments = [OsStr::new(option), self.elf.as_os_str()];
        tool::output(&self.toolchain.join(name), &arguments, step).map_err(ElfError::Tool)
    }
}

/// Checks that `elf` is a Pico 2 firmware built from the file at `source`,
/// with the tools in `toolchain`, and returns what the checks established.
pub(crate) fn check(toolchain: &Path, elf: &Path, source: &Path) -> Result<CheckedElf, ElfError> {
    let tools = Tools { elf, toolchain };
    check_header(text(&tools.run(READELF, "-hW", Step::Header)?)?)?;
    check_attributes(text(&tools.run(READELF, "-AW", Step::Attributes)?)?)?;
    let sections_text = tools.run(READELF, "-SW", Step::Sections)?;
    let sections = sections(text(&sections_text)?);
    check_sections(&sections)?;
    check_program_headers(text(&tools.run(READELF, "-lW", Step::ProgramHeaders)?)?)?;
    check_undefined(text(&tools.run(NM, "-u", Step::Undefined)?)?)?;
    check_dynamic(text(&tools.run(READELF, "-dW", Step::Dynamic)?)?)?;
    let map = memory_map(text(&tools.run(NM, "-n", Step::Symbols)?)?)?;
    let sizes = check_memory(&map, &sections)?;
    let (build_id, source_sha256) = identity(toolchain, elf)?;
    check_source(&source_sha256, source)?;
    Ok(CheckedElf { build_id, sizes, source_sha256 })
}

/// Checks the ELF header of `readelf -hW`.
fn check_header(header: &str) -> Result<(), ElfError> {
    if let Some(&line) = HEADER_LINES.iter().find(|line| !header.contains(*line)) {
        return Err(ElfError::MissingHeaderLine { line });
    }
    Ok(())
}

/// Checks the attributes of the Cortex-M33 of `readelf -AW`.
fn check_attributes(attributes: &str) -> Result<(), ElfError> {
    if let Some(&attribute) =
        ATTRIBUTE_LINES.iter().find(|attribute| !attributes.contains(*attribute))
    {
        return Err(ElfError::MissingAttribute { attribute });
    }
    if attributes.contains(HARD_FLOAT_ATTRIBUTE) {
        return Err(ElfError::UnexpectedHardFloat);
    }
    Ok(())
}

/// Checks the required and the hosted sections, and that every allocated
/// section lies in the flash or in the SRAM.
fn check_sections(sections: &[Section<'_>]) -> Result<(), ElfError> {
    if let Some(&name) = REQUIRED_SECTIONS.iter().find(|name| !has_section(sections, name)) {
        return Err(ElfError::MissingSection { name });
    }
    if let Some(&name) = HOSTED_SECTIONS.iter().find(|name| has_section(sections, name)) {
        return Err(ElfError::UnexpectedSection { name });
    }
    for section in sections {
        if section.size == 0 || !section.flags.contains('A') {
            continue;
        }
        let end = section.address.saturating_add(section.size);
        let in_flash = FLASH_START <= section.address && end <= FLASH_END;
        let in_sram = SRAM_START <= section.address && end <= SRAM_END;
        if !in_flash && !in_sram {
            return Err(ElfError::InvalidSectionPlacement);
        }
    }
    Ok(())
}

/// Returns whether a section is named `name`.
fn has_section(sections: &[Section<'_>], name: &str) -> bool {
    sections.iter().any(|section| section.name == name)
}

/// Checks the program headers of `readelf -lW`: no loaded segment is
/// writable and executable, and the stack is declared and not executable.
fn check_program_headers(headers: &str) -> Result<(), ElfError> {
    let mut stack_seen = false;
    for line in headers.lines() {
        let count = line.split_ascii_whitespace().count();
        let Some(kind) = line.split_ascii_whitespace().next() else { continue };
        if count < PROGRAM_HEADER_FIELDS {
            continue;
        }
        let writable = has_flag(line, count, "W");
        let executable = has_flag(line, count, "E");
        if kind == "LOAD" && writable && executable {
            return Err(ElfError::UnexpectedWritableExecutable);
        }
        if kind == "GNU_STACK" {
            stack_seen = true;
            if executable {
                return Err(ElfError::UnexpectedExecutableStack);
            }
        }
    }
    if !stack_seen {
        return Err(ElfError::MissingStackDeclaration);
    }
    Ok(())
}

/// Returns whether the flags of a program header line of `count` fields
/// hold `flag`. The flags stand between the six fields before them and the
/// alignment after them.
fn has_flag(line: &str, count: usize, flag: &str) -> bool {
    let flag_count = count.saturating_sub(PROGRAM_HEADER_OTHER_FIELDS);
    let mut flags = line.split_ascii_whitespace().skip(PROGRAM_HEADER_FLAGS_START).take(flag_count);
    flags.any(|field| field == flag)
}

/// Checks that `nm -u` lists no symbol.
const fn check_undefined(undefined: &str) -> Result<(), ElfError> {
    if !undefined.trim_ascii().is_empty() {
        return Err(ElfError::UnexpectedSymbols);
    }
    Ok(())
}

/// Checks that `readelf -dW` finds no dynamic section.
fn check_dynamic(dynamic: &str) -> Result<(), ElfError> {
    if !dynamic.contains(NO_DYNAMIC_SECTION) {
        return Err(ElfError::UnexpectedDynamicSection);
    }
    Ok(())
}

/// Checks the memory map against the Pico 2 flash and SRAM and returns the
/// sizes of the firmware.
fn check_memory(map: &MemoryMap, sections: &[Section<'_>]) -> Result<Sizes, ElfError> {
    if map.flash_start != FLASH_START {
        return Err(ElfError::FlashStartMismatch);
    }
    if map.flash_end > FLASH_END {
        return Err(ElfError::FlashTooLarge);
    }
    let heap_ordered = SRAM_START <= map.heap_limit && map.heap_limit <= map.stack_limit;
    let stack_ordered = map.stack_limit <= map.stack_bottom
        && map.stack_bottom < map.stack_top
        && map.stack_top <= SRAM_END;
    let ordered = heap_ordered && stack_ordered;
    if !ordered {
        return Err(ElfError::InvalidMemoryMap);
    }
    let linked = map.flash_end.saturating_sub(map.flash_start);
    let static_storage = static_bytes(sections);
    if linked > FLASH_END - FLASH_START || static_storage > SRAM_END - SRAM_START {
        return Err(ElfError::StorageTooLarge);
    }
    let stack_reserved = map.stack_top.saturating_sub(map.stack_bottom);
    Ok(Sizes { linked, stack_reserved, static_storage })
}

/// Returns the bytes of the allocated sections in the SRAM, the heap and the
/// stacks left out.
fn static_bytes(sections: &[Section<'_>]) -> i128 {
    let mut total: i128 = 0;
    for section in sections {
        let counted = !UNCOUNTED_SECTIONS.contains(&section.name)
            && section.flags.contains('A')
            && (SRAM_START..SRAM_END).contains(&section.address);
        if counted {
            total = total.saturating_add(section.size);
        }
    }
    total
}

/// Returns the text of a tool's output.
const fn text(output: &[u8]) -> Result<&str, ElfError> {
    let Ok(text) = str::from_utf8(output) else { return Err(ElfError::InvalidToolEncoding) };
    Ok(text)
}

/// Returns the sections of `readelf -SW`, by name: a name that appears twice
/// keeps its first place and takes the later line, as a Python `dict` does.
fn sections<'text>(table: &'text str) -> Vec<Section<'text>> {
    let mut sections: Vec<Section<'text>> = Vec::new();
    for line in table.lines() {
        let Some(section) = section_line(line) else { continue };
        match sections.iter_mut().find(|known| known.name == section.name) {
            Some(known) => *known = section,
            None => sections.push(section),
        }
    }
    sections
}

/// Reads one line of the section table: what Python's expression
/// `^\s*\[\s*\d+\]\s+(\S+)\s+\S+\s+([0-9a-fA-F]+)\s+[0-9a-fA-F]+\s+([0-9a-fA-F]+)\s+\S+\s+([A-Z]*)\s+`
/// matches, or `None`.
///
/// Properties: totality, for every line the function returns a section or
/// `None`. No fuzz target exists: the workspace has not set up `cargo fuzz`.
fn section_line(line: &str) -> Option<Section<'_>> {
    let after_open = line.trim_ascii_start().strip_prefix('[')?;
    let (number, after_number) = after_open.trim_ascii_start().split_once(']')?;
    if number.is_empty() || !number.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let mut rest = after_number;
    let name = field(&mut rest)?;
    let _: &str = field(&mut rest)?;
    let address = hex(field(&mut rest)?)?;
    let _: i128 = hex(field(&mut rest)?)?;
    let size = hex(field(&mut rest)?)?;
    let _: &str = field(&mut rest)?;
    let flags = flags(rest)?;
    Some(Section { address, flags, name, size })
}

/// Whether `letter` is ASCII whitespace.
const fn is_ascii_whitespace(letter: char) -> bool {
    letter.is_ascii_whitespace()
}

/// Takes the whitespace and the field at the front of `rest`. The field must
/// be followed by whitespace.
fn field<'text>(rest: &mut &'text str) -> Option<&'text str> {
    let trimmed = rest.trim_ascii_start();
    if trimmed.len() == rest.len() {
        return None;
    }
    let end = trimmed.find(is_ascii_whitespace)?;
    let (value, after) = trimmed.split_at_checked(end)?;
    *rest = after;
    Some(value)
}

/// Reads the flags column: `\s+([A-Z]*)\s+`, preferring the longest flags.
fn flags(rest: &str) -> Option<&str> {
    let gap = rest.bytes().take_while(u8::is_ascii_whitespace).count();
    let trimmed = rest.trim_ascii_start();
    let letters = trimmed.bytes().take_while(u8::is_ascii_uppercase).count();
    let (flags, after) = trimmed.split_at_checked(letters)?;
    if !flags.is_empty() && after.starts_with(is_ascii_whitespace) {
        return Some(flags);
    }
    // `\s+` gives one character of a longer gap to the second `\s+`, and the flags are empty.
    if gap > 1 {
        return Some("");
    }
    None
}

/// Parses hex digits, as Python's `int(text, 16)` after `[0-9a-fA-F]+`.
fn hex(text: &str) -> Option<i128> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    i128::from_str_radix(text, HEX_RADIX).ok()
}

/// Reads the memory-map boundary symbols from `nm -n`. A symbol listed twice
/// takes its later address, as a Python `dict` does.
///
/// Properties: totality, for every listing the function returns `Ok` or
/// `Err`. No fuzz target exists: the workspace has not set up `cargo fuzz`.
fn memory_map(listing: &str) -> Result<MemoryMap, ElfError> {
    let mut found: [Option<i128>; MEMORY_MAP_SYMBOLS.len()] = [None; MEMORY_MAP_SYMBOLS.len()];
    for line in listing.lines() {
        let mut fields = line.split_ascii_whitespace();
        let address = fields.next();
        let kind = fields.next();
        let name = fields.next();
        if kind.is_none() || fields.next().is_some() {
            continue;
        }
        let (Some(address), Some(name)) = (address, name) else { continue };
        if !address.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            continue;
        }
        let Some(slot) = MEMORY_MAP_SYMBOLS.iter().position(|symbol| *symbol == name) else {
            continue;
        };
        let Ok(value) = i128::from_str_radix(address, HEX_RADIX) else {
            return Err(ElfError::SymbolTooLarge);
        };
        if let Some(entry) = found.get_mut(slot) {
            *entry = Some(value);
        }
    }
    let [
        Some(flash_start),
        Some(flash_end),
        Some(heap_limit),
        Some(stack_limit),
        Some(stack_bottom),
        Some(stack_top),
    ] = found
    else {
        return Err(ElfError::MissingMemoryMap);
    };
    Ok(MemoryMap { flash_end, flash_start, heap_limit, stack_bottom, stack_limit, stack_top })
}

/// Checks that `expected` is the SHA-256 digest of the file at `source`.
fn check_source(expected: &Digest, source: &Path) -> Result<(), ElfError> {
    let digest = tool::sha256(source).map_err(ElfError::SourceDigest)?;
    if *expected != digest {
        return Err(ElfError::SourceMismatch);
    }
    Ok(())
}

/// Reads the build and source digests from the identity section of `elf`.
/// The ELF is read and not changed: `objcopy` writes its copy to `/dev/null`.
pub(crate) fn identity(toolchain: &Path, elf: &Path) -> Result<(Digest, Digest), ElfError> {
    let program = toolchain.join(OBJCOPY);
    let arguments = [
        OsStr::new("--dump-section"),
        OsStr::new(IDENTITY_TARGET),
        elf.as_os_str(),
        OsStr::new(DISCARDED_COPY),
    ];
    let dumped = tool::output(&program, &arguments, Step::Identity).map_err(ElfError::Tool)?;
    parse_identity(&dumped)
}

/// Reads `<build digest>:<source digest>`, with trailing NUL bytes dropped.
///
/// Properties: totality, for every input the function returns `Ok` or
/// `Err`. No fuzz target exists: the workspace has not set up `cargo fuzz`.
pub(crate) fn parse_identity(dumped: &[u8]) -> Result<(Digest, Digest), ElfError> {
    let mut value = dumped;
    // Bound: each pass drops one trailing zero byte from `value`.
    while let [rest @ .., 0] = value {
        value = rest;
    }
    if !value.is_ascii() {
        return Err(ElfError::InvalidIdentityEncoding);
    }
    let Some((build, [b':', source @ ..])) =
        value.split_first_chunk::<{ tool::DIGEST_HEX_BYTES }>()
    else {
        return Err(ElfError::MalformedIdentity);
    };
    let Ok(source) = <[u8; tool::DIGEST_HEX_BYTES]>::try_from(source) else {
        return Err(ElfError::MalformedIdentity);
    };
    let build_id = Digest::parse(build).ok_or(ElfError::MalformedIdentity)?;
    let source_sha256 = Digest::parse(&source).ok_or(ElfError::MalformedIdentity)?;
    Ok((build_id, source_sha256))
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};
    use std::time::SystemTime;

    use allocators::{AllocationCounts, CountingSystem};

    use super::*;
    use crate::tests::{self, Generator, Scratch};

    /// Pieces of `readelf` and `nm` lines, joined by the generated tests.
    const TOOL_PIECES: [&[u8]; 14] = [
        b"  [ 1] ",
        b"[",
        b"]",
        b".text ",
        b"PROGBITS ",
        b"10000000 ",
        b"ffffffffffffffffffffffffffffffffff ",
        b"00 ",
        b"AX ",
        b"a ",
        b" ",
        b"\n",
        b"T __StackTop",
        b"\xc3\xa9",
    ];

    /// The pinned GNU Arm tools, from the package directory the tests run in.
    const TOOLCHAIN: &str = "../../../references/arm-gnu-toolchain/bin";

    /// The section table lines of a firmware, and lines that differ from them.
    const SECTION_VECTORS: [SectionVector; 12] = [
        SectionVector {
            line: "  [ 0]                   NULL            00000000 000000 000000 00      0   0  0",
            read: Some(Section { address: 0, flags: "", name: "NULL", size: 0 }),
        },
        SectionVector {
            line: "  [ 1] .text             PROGBITS        10000000 001000 04bb98 00  AX  0   0  8",
            read: Some(Section {
                address: 0x1000_0000,
                flags: "AX",
                name: ".text",
                size: 0x4_BB98,
            }),
        },
        SectionVector {
            line: "  [ 3] .bittensor_metal_identity PROGBITS        100b9e84 0bae84 000082 00   A  0   0  4",
            read: Some(Section {
                address: 0x100B_9E84,
                flags: "A",
                name: ".bittensor_metal_identity",
                size: 0x82,
            }),
        },
        SectionVector {
            line: "  [10] .tbss             NOBITS          20001454 000000 000000 00 WAT  0   0  1",
            read: Some(Section { address: 0x2000_1454, flags: "WAT", name: ".tbss", size: 0 }),
        },
        SectionVector {
            line: "  [17] .ARM.attributes   ARM_ATTRIBUTES  00000000 0bd288 000038 00      0   0  1",
            read: Some(Section { address: 0, flags: "", name: ".ARM.attributes", size: 0x38 }),
        },
        SectionVector {
            line: "  [28] .symtab           SYMTAB          00000000 159798 009c90 10     29 2074  4",
            read: Some(Section { address: 0, flags: "", name: ".symtab", size: 0x9C90 }),
        },
        SectionVector {
            line: "  [Nr] Name              Type            Addr     Off    Size   ES Flg Lk Inf Al",
            read: None,
        },
        SectionVector {
            line: "  [ 2] .rodata PROGBITS 1004bb98 04cb98 06e2ec 00 A 0 0 8",
            read: Some(Section {
                address: 0x1004_BB98,
                flags: "A",
                name: ".rodata",
                size: 0x6_E2EC,
            }),
        },
        SectionVector {
            line: "  [ 2] .rodata PROGBITS 1004bb98 04cb98 06e2ec 00 a 0 0 8",
            read: None,
        },
        SectionVector { line: "  [ 2] .x PROGBITS 1004bb98 04cb98 06e2ec 00 A", read: None },
        SectionVector {
            line: "  [ 2] .x PROGBITS 1004bb98 04cb98 06e2ec 00  0 0 8",
            read: Some(Section { address: 0x1004_BB98, flags: "", name: ".x", size: 0x6_E2EC }),
        },
        SectionVector {
            line: "[2] .x T 10 0 20 00 WA 0",
            read: Some(Section { address: 0x10, flags: "WA", name: ".x", size: 0x20 }),
        },
    ];

    /// The memory map of a firmware, as `nm -n` lists it.
    const SYMBOLS: &str = "10000000 T __flash_binary_start\n\
                           100bb288 R __flash_binary_end\n\
                           20033c0c B __end__\n\
                           2003440c B __HeapLimit\n\
                           20034420 B __StackLimit\n\
                           20034420 B __StackBottom\n\
                           20044420 B __StackTop\n";

    /// A line of the section table of `readelf -SW`, and the section the
    /// regular expression of `pico2.py` reads from it.
    struct SectionVector {
        line: &'static str,
        read: Option<Section<'static>>,
    }

    /// Returns a section.
    fn section(
        name: &'static str,
        address: i128,
        size: i128,
        flags: &'static str,
    ) -> Section<'static> {
        Section { address, flags, name, size }
    }

    /// Returns the sections of a firmware that passes the checks.
    fn firmware_sections() -> [Section<'static>; 7] {
        [
            section(".text", 0x1000_0000, 0x1000, "AX"),
            section(".data", 0x2000_0000, 0x100, "WA"),
            section(".bss", 0x2000_0100, 0x200, "WA"),
            section(".heap", 0x2000_0300, 0x800, "A"),
            section(".stack_dummy", 0x2000_1000, 0x1000, "A"),
            section(IDENTITY_SECTION, 0x1000_1000, 0x82, "A"),
            section(".debug_info", 0, 0x500, ""),
        ]
    }

    /// Returns the memory map of `SYMBOLS`.
    fn map() -> MemoryMap {
        memory_map(SYMBOLS).unwrap()
    }

    #[test]
    fn scanning_elf_sections_and_symbols_makes_zero_allocations() {
        let line = SECTION_VECTORS[1].line;
        let headers = "  LOAD           0x001000 0x10000000 0x10000000 0x01000 0x01000 R E 0x1000\n\
                       GNU_STACK      0x000000 0x00000000 0x00000000 0x00000 0x00000 RW  0x10\n";
        let before = CountingSystem::counts();
        let parsed = section_line(line);
        let mapped = memory_map(SYMBOLS).unwrap();
        check_program_headers(headers).unwrap();
        let after = CountingSystem::counts();
        assert_eq!(parsed, SECTION_VECTORS[1].read);
        assert_eq!(mapped.flash_start, FLASH_START);
        assert_eq!(after.since(before), AllocationCounts::ZERO);
    }

    /// A relocatable ARM ELF of an identity section and a section-name table:
    /// the 52-byte header, the 130-byte identity, the 37-byte name table, one
    /// byte of padding, and three 40-byte section headers from offset 220.
    fn fixture_elf() -> Vec<u8> {
        let mut elf = vec![0x7F, b'E', b'L', b'F', 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        for half in [2_u16, 40] {
            elf.extend(half.to_le_bytes());
        }
        for word in [1_u32, 0, 0, 220, 0x0500_0200] {
            elf.extend(word.to_le_bytes());
        }
        for half in [52_u16, 0, 0, 40, 3, 2] {
            elf.extend(half.to_le_bytes());
        }
        elf.extend([b'a'; 64]);
        elf.push(b':');
        elf.extend([b'b'; 64]);
        elf.push(0);
        elf.extend(b"\0.bittensor_metal_identity\0.shstrtab\0");
        elf.extend([0; 41]);
        for word in [1_u32, 1, 0, 0, 52, 130, 0, 0, 1, 0, 27, 3, 0, 0, 182, 37, 0, 0, 1, 0] {
            elf.extend(word.to_le_bytes());
        }
        elf
    }

    #[test]
    fn section_line_reads_what_python_reads() {
        for vector in SECTION_VECTORS {
            assert_eq!(section_line(vector.line), vector.read, "{}", vector.line);
        }
    }

    #[test]
    fn sections_keeps_the_first_place_and_the_last_line_of_a_name() {
        let table =
            "  [ 1] .a T 10 0 20 00 A 0\n  [ 2] .b T 30 0 40 00 A 0\n  [ 3] .a T 50 0 60 00 WA 0\n";
        let found = sections(table);
        assert_eq!(
            found.as_slice(),
            [section(".a", 0x50, 0x60, "WA"), section(".b", 0x30, 0x40, "A")]
        );
    }

    #[test]
    fn check_sections_accepts_a_firmware() {
        assert!(matches!(check_sections(&firmware_sections()), Ok(())));
    }

    #[test]
    fn check_sections_rejects_a_missing_section() {
        let found: Vec<Section<'_>> =
            firmware_sections().into_iter().filter(|section| section.name != ".bss").collect();
        let failure = check_sections(&found).unwrap_err();
        assert!(matches!(failure, ElfError::MissingSection { name: ".bss" }), "{failure:?}");
    }

    #[test]
    fn check_sections_rejects_a_hosted_section() {
        let mut found = Vec::from(firmware_sections());
        found.push(section(".dynamic", 0, 0x10, "WA"));
        let failure = check_sections(&found).unwrap_err();
        assert!(matches!(failure, ElfError::UnexpectedSection { name: ".dynamic" }), "{failure:?}");
    }

    #[test]
    fn check_sections_rejects_an_allocated_section_outside_flash_and_sram() {
        let mut found = Vec::from(firmware_sections());
        found.push(section(".far", SRAM_END - 0x10, 0x20, "A"));
        let failure = check_sections(&found).unwrap_err();
        assert!(matches!(failure, ElfError::InvalidSectionPlacement), "{failure:?}");
    }

    #[test]
    fn check_header_rejects_a_missing_line() {
        let header =
            "Class:                             ELF32\nType:                              EXEC\n";
        let failure = check_header(header).unwrap_err();
        assert!(
            matches!(failure, ElfError::MissingHeaderLine { line } if line.starts_with("Data:")),
            "{failure:?}"
        );
    }

    #[test]
    fn check_header_accepts_a_cortex_m33_executable() {
        assert!(matches!(check_header(&HEADER_LINES.join("\n")), Ok(())));
    }

    #[test]
    fn check_attributes_rejects_a_missing_attribute_and_hard_float() {
        let missing = check_attributes("Tag_CPU_arch: v8-M.mainline\n").unwrap_err();
        assert!(
            matches!(
                missing,
                ElfError::MissingAttribute { attribute: "Tag_CPU_arch_profile: Microcontroller" }
            ),
            "{missing:?}"
        );
        let hard = format!("{}\n{HARD_FLOAT_ATTRIBUTE}\n", ATTRIBUTE_LINES.join("\n"));
        let failure = check_attributes(&hard).unwrap_err();
        assert!(matches!(failure, ElfError::UnexpectedHardFloat), "{failure:?}");
        assert!(matches!(check_attributes(&ATTRIBUTE_LINES.join("\n")), Ok(())));
    }

    #[test]
    fn check_program_headers_reads_the_flags_between_the_sizes_and_the_alignment() {
        let valid = "  LOAD           0x001000 0x10000000 0x10000000 0xbb274 0xbb274 R E 0x1000\n  \
                     GNU_STACK      0x000000 0x00000000 0x00000000 0x00000 0x00000 RW  0x10\n";
        assert!(matches!(check_program_headers(valid), Ok(())));
    }

    #[test]
    fn check_program_headers_rejects_a_writable_executable_segment() {
        let headers =
            "  LOAD 0x0 0x0 0x0 0x10 0x10 RWE 0x4\n  LOAD 0x0 0x0 0x0 0x10 0x10 R W E 0x4\n";
        let failure = check_program_headers(headers).unwrap_err();
        assert!(matches!(failure, ElfError::UnexpectedWritableExecutable), "{failure:?}");
    }

    #[test]
    fn check_program_headers_rejects_an_executable_stack() {
        let failure =
            check_program_headers("  GNU_STACK 0x0 0x0 0x0 0x0 0x0 RW E 0x10\n").unwrap_err();
        assert!(matches!(failure, ElfError::UnexpectedExecutableStack), "{failure:?}");
    }

    #[test]
    fn check_program_headers_rejects_a_stack_line_without_its_alignment() {
        let failure = check_program_headers("  GNU_STACK 0x0 0x0 0x0 0x0 0x0 RW\n").unwrap_err();
        assert!(matches!(failure, ElfError::MissingStackDeclaration), "{failure:?}");
    }

    #[test]
    fn check_undefined_accepts_an_empty_listing() {
        assert!(matches!(check_undefined(" \n"), Ok(())));
    }

    #[test]
    fn check_undefined_rejects_an_imported_symbol() {
        let failure = check_undefined("         U memcpy\n").unwrap_err();
        assert!(matches!(failure, ElfError::UnexpectedSymbols), "{failure:?}");
    }

    #[test]
    fn check_dynamic_accepts_an_elf_without_a_dynamic_section() {
        assert!(matches!(check_dynamic("\nThere is no dynamic section in this file.\n"), Ok(())));
    }

    #[test]
    fn check_dynamic_rejects_a_dynamic_section() {
        let failure =
            check_dynamic("Dynamic section at offset 0x0 contains 2 entries:\n").unwrap_err();
        assert!(matches!(failure, ElfError::UnexpectedDynamicSection), "{failure:?}");
    }

    #[test]
    fn memory_map_takes_the_later_address_of_a_repeated_symbol() {
        let listing = format!("{SYMBOLS}10000100 T __flash_binary_start\n  w __gmon_start__\n");
        assert_eq!(memory_map(&listing).unwrap().flash_start, 0x1000_0100);
    }

    #[test]
    fn memory_map_rejects_a_missing_symbol() {
        let failure = memory_map(&SYMBOLS.replace("__StackTop", "__stack_top")).unwrap_err();
        assert!(matches!(failure, ElfError::MissingMemoryMap), "{failure:?}");
    }

    #[test]
    fn memory_map_rejects_an_address_past_128_bits() {
        let listing = SYMBOLS.replace("20044420 B", "1000000000000000000000000000000000 B");
        let failure = memory_map(&listing).unwrap_err();
        assert!(matches!(failure, ElfError::SymbolTooLarge), "{failure:?}");
    }

    #[test]
    fn check_memory_returns_the_sizes_of_the_firmware() {
        let sizes = check_memory(&map(), &firmware_sections()).unwrap();
        assert_eq!(
            sizes,
            Sizes { linked: 0xB_B288, stack_reserved: 0x1_0000, static_storage: 0x300 }
        );
    }

    #[test]
    fn check_memory_rejects_a_flash_image_away_from_the_flash_start() {
        let listing = SYMBOLS.replace("10000000 T", "10000100 T");
        let failure =
            check_memory(&memory_map(&listing).unwrap(), &firmware_sections()).unwrap_err();
        assert!(matches!(failure, ElfError::FlashStartMismatch), "{failure:?}");
    }

    #[test]
    fn check_memory_rejects_a_flash_image_past_the_flash() {
        let listing = SYMBOLS.replace("100bb288", "10400001");
        let failure =
            check_memory(&memory_map(&listing).unwrap(), &firmware_sections()).unwrap_err();
        assert!(matches!(failure, ElfError::FlashTooLarge), "{failure:?}");
    }

    #[test]
    fn check_memory_rejects_a_heap_or_stack_outside_the_sram_order() {
        for listing in
            [SYMBOLS.replace("20044420", "20034420"), SYMBOLS.replace("2003440c", "1fffffff")]
        {
            let failure =
                check_memory(&memory_map(&listing).unwrap(), &firmware_sections()).unwrap_err();
            assert!(matches!(failure, ElfError::InvalidMemoryMap), "{listing}");
        }
    }

    #[test]
    fn check_memory_accepts_static_storage_that_fills_the_sram() {
        let mut found = Vec::from(firmware_sections());
        found.push(section(".big", SRAM_START, SRAM_END - SRAM_START - 0x300, "WA"));
        let sizes = check_memory(&map(), &found).unwrap();
        assert_eq!(sizes.static_storage, SRAM_END - SRAM_START);
    }

    #[test]
    fn check_memory_rejects_static_storage_past_the_sram() {
        let mut found = Vec::from(firmware_sections());
        found.push(section(".big", SRAM_START, SRAM_END - SRAM_START - 0x300 + 1, "WA"));
        let failure = check_memory(&map(), &found).unwrap_err();
        assert!(matches!(failure, ElfError::StorageTooLarge), "{failure:?}");
    }

    #[test]
    fn text_rejects_output_that_is_not_utf8() {
        assert!(matches!(text(b"\xff"), Err(ElfError::InvalidToolEncoding)));
    }

    #[test]
    fn parse_identity_reads_two_digests_and_drops_trailing_nul_bytes() {
        let dumped = [&[b'a'; 64][..], b":", &[b'b'; 64], b"\0\0"].concat();
        let (build, source) = parse_identity(&dumped).unwrap();
        assert_eq!(build.as_bytes(), &[b'a'; 64]);
        assert_eq!(source.as_bytes(), &[b'b'; 64]);
    }

    #[test]
    fn parse_identity_rejects_a_byte_outside_ascii() {
        let dumped = [&[b'a'; 64][..], b":\xc3\xa9"].concat();
        assert!(matches!(parse_identity(&dumped), Err(ElfError::InvalidIdentityEncoding)));
    }

    #[test]
    fn parse_identity_rejects_an_identity_without_two_digests() {
        let cases = [
            [&[b'a'; 64][..], b";", &[b'b'; 64]].concat(),
            [&[b'A'; 64][..], b":", &[b'b'; 64]].concat(),
            [&[b'a'; 64][..], b":", &[b'b'; 63]].concat(),
            [&[b'a'; 64][..], b":", &[b'b'; 65]].concat(),
        ];
        for dumped in cases {
            assert!(
                matches!(parse_identity(&dumped), Err(ElfError::MalformedIdentity)),
                "{dumped:?}"
            );
        }
    }

    #[test]
    fn identity_reads_the_section_and_leaves_the_elf_unchanged() {
        let scratch = Scratch::new("elf-identity");
        let path = scratch.write("identity.elf", &fixture_elf());
        File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(SystemTime::UNIX_EPOCH)
            .unwrap();
        let read = identity(Path::new(TOOLCHAIN), &path);
        let after = tests::content(&path);
        let modified = fs::metadata(&path).unwrap().modified().unwrap();
        scratch.remove();
        let (build, source) = read.unwrap();
        assert_eq!((build.as_bytes(), source.as_bytes()), (&[b'a'; 64], &[b'b'; 64]));
        assert_eq!(after, fixture_elf());
        assert_eq!(modified, SystemTime::UNIX_EPOCH);
    }

    #[test]
    fn identity_reports_an_elf_objcopy_cannot_read() {
        let scratch = Scratch::new("elf-absent");
        let failure = identity(Path::new(TOOLCHAIN), &scratch.path("absent.elf")).unwrap_err();
        scratch.remove();
        assert!(
            matches!(failure, ElfError::Tool(ToolError::UnexpectedStatus { step: Step::Identity })),
            "{failure:?}"
        );
    }

    #[test]
    fn check_reports_a_tool_that_cannot_start() {
        let scratch = Scratch::new("elf-no-toolchain");
        let failure =
            check(&scratch.path("bin"), Path::new("a.elf"), Path::new("a.c")).unwrap_err();
        scratch.remove();
        assert!(
            matches!(failure, ElfError::Tool(ToolError::Spawn { step: Step::Header, source: _ })),
            "{failure:?}"
        );
    }

    #[test]
    fn check_source_accepts_the_digest_of_the_source() {
        let scratch = Scratch::new("elf-source");
        let path = scratch.write("source.elf", &fixture_elf());
        let digest =
            Digest::parse(b"2de1e90baea6487ed609d78ecde75ccb92d07b793862ecad42e7b6571349f5be")
                .unwrap();
        let result = check_source(&digest, &path);
        scratch.remove();
        assert!(matches!(result, Ok(())), "{result:?}");
    }

    #[test]
    fn check_source_rejects_another_digest() {
        let scratch = Scratch::new("elf-other-source");
        let path = scratch.write("source.elf", &fixture_elf());
        let result = check_source(&Digest::parse(&[b'0'; 64]).unwrap(), &path);
        scratch.remove();
        assert!(matches!(result, Err(ElfError::SourceMismatch)), "{result:?}");
    }

    #[test]
    fn check_source_reports_a_source_that_cannot_be_digested() {
        let scratch = Scratch::new("elf-absent-source");
        let digest = Digest::parse(&[b'0'; 64]).unwrap();
        let failure = check_source(&digest, &scratch.path("absent.c"));
        scratch.remove();
        assert!(
            matches!(failure, Err(ElfError::SourceDigest(DigestError::Open(_)))),
            "{failure:?}"
        );
    }

    #[test]
    fn section_line_returns_for_every_generated_line() {
        let mut generator = Generator::new(0x454C_4653_4543_0001);
        for _ in 0..tests::DRAWS {
            let bytes = generator.joined(&TOOL_PIECES, 16);
            let Ok(line) = str::from_utf8(&bytes) else { continue };
            let Some(section) = section_line(line) else { continue };
            assert!(line.contains(section.name), "{line}");
        }
    }

    #[test]
    fn memory_map_returns_for_every_generated_listing() {
        let mut generator = Generator::new(0x454C_464D_4150_0001);
        for _ in 0..tests::DRAWS {
            let bytes = generator.joined(&TOOL_PIECES, 24);
            let Ok(listing) = str::from_utf8(&bytes) else { continue };
            let Ok(map) = memory_map(&format!("{SYMBOLS}{listing}")) else { continue };
            assert!(map.stack_top >= 0, "{listing}");
        }
    }

    #[test]
    fn parse_identity_returns_for_every_generated_identity() {
        let pieces: [&[u8]; 6] = [&[b'a'; 64], &[b'b'; 32], b":", b"\0", b"A", b"\xc3\xa9"];
        let mut generator = Generator::new(0x454C_4649_4445_0001);
        for _ in 0..tests::DRAWS {
            let dumped = generator.joined(&pieces, 6);
            let Ok((build, _)) = parse_identity(&dumped) else { continue };
            assert!(dumped.starts_with(build.as_bytes()), "{dumped:?}");
        }
    }
}
