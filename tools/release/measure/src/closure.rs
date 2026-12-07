//! The link of each retained signing and traversal closure against the archive, and the report
//! of its allocated sections and their inputs.

use core::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use crate::command::{self, CommandLine, Shell};
use crate::json::{Json, Members};
use crate::link_map::{self, Contribution, Section, Sections};
use crate::{Abi, Location, RunError, path, text};

/// The consumer of the base closure, which retains the qualification roots.
pub(crate) const RETAINED_CONSUMER: &str = "retained_consumer.c";

/// The consumer of every other closure, which retains the roots its macro selects.
pub(crate) const SIGNING_CLOSURES: &str = "signing_closures.c";

/// The support code of the freestanding target.
pub(crate) const SUPPORT: &str = "freestanding.cpp";

/// Name of the retained disassembly of the whole archive.
const DISASSEMBLY_NAME: &str = "archive-disassembly.txt";

/// Name of the header of the C interface in the include directory.
const HEADER_NAME: &str = "bittensor_metal.h";

/// Cast that marks a C interface function as a root of a consumer.
const ROOT_CAST: &str = "(Function)";

/// Prefix of the name of every C interface function.
const ROOT_PREFIX: &str = "bittensor_metal_";

/// Name of the object of the support code in the work directory.
const SUPPORT_OBJECT: &str = "support.o";

/// Name of the object of the consumer in the work directory.
const PROBE_OBJECT: &str = "probe.o";

/// Flags of the compiler that select the Cortex-M33 target, before the floating-point ABI.
const TARGET_FLAGS: [&str; 3] = ["-mcpu=cortex-m33", "-mthumb", "-march=armv8-m.main+fp+dsp"];

/// Flag of the compiler that follows the floating-point ABI.
const SECURE_FLAG: &str = "-mcmse";

/// Flags of every compile after the target.
const GENERATION_FLAGS: [&str; 7] = [
    "-Oz",
    "-ffreestanding",
    "-ffunction-sections",
    "-fdata-sections",
    "-fno-unwind-tables",
    "-fno-asynchronous-unwind-tables",
    "-DBITTENSOR_METAL_STATIC",
];

/// What the report says the measurement covers.
const SCOPE: &str = "Link/allocated-section attribution only. RAM profiles place code/constants in RAM. No caller buffers or stack are reserved; real execution and their accounting are separate gates.";

/// Every closure, in the order in which they are linked.
const CLOSURES: [Closure; 7] = [
    Closure::Baseline77,
    Closure::Ordinary,
    Closure::Preimage,
    Closure::Shield,
    Closure::OrderRaw,
    Closure::Keys,
    Closure::Union,
];

/// Every layout, in the order in which each closure is linked.
const LAYOUTS: [Layout; 2] = [Layout::Default, Layout::Ram];

/// A set of C interface functions that a consumer retains.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Closure {
    /// The 77 qualification roots of the retained consumer.
    Baseline77,
    /// The mnemonic, key, signing and SS58 roots that `MEASURE_KEYS` selects.
    Keys,
    /// The roots of an ordinary signed extrinsic, which `MEASURE_ORDINARY` selects.
    Ordinary,
    /// The roots of a raw order, which `MEASURE_ORDER` selects.
    OrderRaw,
    /// The roots of a call preimage, which `MEASURE_PREIMAGE` selects.
    Preimage,
    /// The roots of a Shield encryption, which `MEASURE_SHIELD` selects.
    Shield,
    /// The roots of every other signing closure, which `MEASURE_UNION` selects.
    Union,
}

impl Closure {
    /// The name of the closure in the report and the evidence file names.
    const fn name(self) -> &'static str {
        match self {
            Self::Baseline77 => "baseline77",
            Self::Keys => "keys",
            Self::Ordinary => "ordinary",
            Self::OrderRaw => "order_raw",
            Self::Preimage => "preimage",
            Self::Shield => "shield",
            Self::Union => "union",
        }
    }

    /// The compiler flag that defines the macro of the closure in the signing consumer, or `None`
    /// for the retained consumer.
    const fn definition(self) -> Option<&'static str> {
        match self {
            Self::Baseline77 => None,
            Self::Keys => Some("-DMEASURE_KEYS"),
            Self::Ordinary => Some("-DMEASURE_ORDINARY"),
            Self::OrderRaw => Some("-DMEASURE_ORDER"),
            Self::Preimage => Some("-DMEASURE_PREIMAGE"),
            Self::Shield => Some("-DMEASURE_SHIELD"),
            Self::Union => Some("-DMEASURE_UNION"),
        }
    }

    /// The consumer that retains the closure, and its location.
    const fn consumer(self) -> (&'static str, Location) {
        match self.definition() {
            None => (RETAINED_CONSUMER, Location::RetainedConsumer),
            Some(_) => (SIGNING_CLOSURES, Location::SigningClosures),
        }
    }

    /// The linker flag that names the entry point of the consumer.
    const fn entry(self) -> &'static str {
        match self.definition() {
            None => "-Wl,-e,qualification",
            Some(_) => "-Wl,-e,footprint",
        }
    }
}

/// The placement of code and constants in a link.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Layout {
    /// The default memory map of the linker.
    Default,
    /// Code and constants at the start of RAM.
    Ram,
}

impl Layout {
    /// The name of the layout in the report and the evidence file names.
    const fn name(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Ram => "ram",
        }
    }

    /// The linker flags of the layout.
    const fn flags(self) -> &'static [&'static str] {
        match self {
            Self::Default => &[],
            Self::Ram => &["-Wl,-Ttext=0x20000000"],
        }
    }
}

/// One closure linked in one layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Image {
    /// The closure.
    pub closure: Closure,
    /// The layout.
    pub layout: Layout,
}

impl fmt::Display for Image {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", self.closure.name(), self.layout.name())
    }
}

/// The files and directories that the measurement reads and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Inputs<'tool> {
    /// The floating-point ABI of the archive.
    pub abi: Abi,
    /// The static library under measurement.
    pub archive: PathBuf,
    /// The GNU Arm C compiler.
    pub compiler: PathBuf,
    /// The directory of the retained evidence files.
    pub evidence: PathBuf,
    /// The directory of the C interface header.
    pub include: PathBuf,
    /// The directory against which the paths that programs print resolve: the working directory
    /// of the process.
    pub root: PathBuf,
    /// The directory of the consumers and the support code.
    pub source: PathBuf,
    /// The source files of this program, each with its path from the checkout root.
    pub tool_sources: &'tool [(String, PathBuf)],
}

/// The tools of the GNU Arm toolchain beside the compiler, and the flags they share.
#[derive(Debug)]
struct Toolchain {
    /// The archive under measurement.
    archive: String,
    /// The compiler.
    compiler: String,
    /// Flags of every compile: the target, then the freestanding code generation flags.
    flags: Vec<String>,
    /// The symbol lister.
    nm: String,
    /// The object file dumper.
    objdump: String,
    /// Flags that select the target.
    target: Vec<String>,
}

/// The first address, the end and the total size of the allocated sections of an image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Extent {
    /// The address after the last byte of the section that ends last.
    end: i128,
    /// The address of the section that starts first.
    start: i128,
    /// The sum of the sizes.
    total: i128,
}

impl Extent {
    /// The extent of `sections`, the allocated sections of `image`.
    fn of(sections: &Sections, image: Image) -> Result<Self, RunError> {
        let mut extent: Option<Self> = None;
        for (_, section) in sections {
            let start = i128::from(section.address);
            let end = i128::from(section.end()?);
            let bytes = i128::from(section.bytes);
            let next = match extent {
                None => Self { end, start, total: bytes },
                Some(sofar) => Self {
                    end: sofar.end.max(end),
                    start: sofar.start.min(start),
                    total: sofar.total.checked_add(bytes).ok_or(RunError::AddressOverflow)?,
                },
            };
            extent = Some(next);
        }
        extent.ok_or(RunError::NoAllocatedSection(image))
    }
}

/// Runs the measurement in the work directory of `shell` and returns the report.
pub(crate) fn measure(shell: &mut Shell<'_>, inputs: &Inputs<'_>) -> Result<Json, RunError> {
    let tools = toolchain(inputs)?;
    let compiler_version = version(shell, &tools.compiler)?;
    let linker_query = CommandLine::new(&tools.compiler, &["-print-prog-name=ld"]);
    let linker = resolve(&inputs.root, text::strip(&shell.run(linker_query)?))?;
    let linker_text = path_text(&linker, Location::Linker)?;
    let linker_version = version(shell, &linker_text)?;
    let mut libgcc_query = CommandLine::new(&tools.compiler, &[]);
    libgcc_query.extend_from(&tools.target);
    libgcc_query.push_all(&["-print-libgcc-file-name"]);
    let libgcc = path::normalized(text::strip(&shell.run(libgcc_query)?));
    let dump = CommandLine::new(&tools.objdump, &["-dr", &tools.archive]);
    let dump_text = shell.run(dump)?;
    let disassembly = retain(&inputs.evidence, DISASSEMBLY_NAME, &dump_text)?;
    compile_support(shell, inputs, &tools)?;
    let measurements = link_all(shell, inputs, &tools)?;
    let compiler = [
        ("path", Json::Text(tools.compiler.clone())),
        ("version", Json::Text(compiler_version)),
        ("sha256", digest(&inputs.compiler, Location::Compiler)?),
    ];
    let linker = [
        ("path", Json::Text(linker_text)),
        ("version", Json::Text(linker_version)),
        ("sha256", digest(&linker, Location::Linker)?),
    ];
    let libgcc_digest = digest(&inputs.root.join(&libgcc), Location::Libgcc)?;
    let header = digest(&inputs.include.join(HEADER_NAME), Location::Header)?;
    let libgcc = object([("path", Json::Text(libgcc)), ("sha256", libgcc_digest)]);
    let report: Members = vec![
        member("abi", text_json(inputs.abi.name())),
        member("compiler", object(compiler)),
        member("archive_sha256", digest(&inputs.archive, Location::Archive)?),
        member("header_sha256", header),
        member("linker", object(linker)),
        member("libgcc", libgcc),
        member("input_sha256", input_digests(inputs)?),
        member("archive_disassembly", disassembly),
        member("commands", shell.to_json()),
        member("measurements", measurements),
        member("scope", text_json(SCOPE)),
    ];
    Ok(Json::Object(report))
}

/// Compiles the consumer of each closure and links it in each layout, and returns the
/// measurements in that order.
fn link_all(
    shell: &mut Shell<'_>,
    inputs: &Inputs<'_>,
    tools: &Toolchain,
) -> Result<Json, RunError> {
    let mut measurements = Vec::new();
    for closure in CLOSURES {
        let consumer = consumer_path(inputs, closure)?;
        let mut compile = compile_command(tools, closure);
        compile.push_all(&["-c", &consumer, "-o", PROBE_OBJECT]);
        let _: String = shell.run(compile)?;
        for layout in LAYOUTS {
            measurements.push(link(shell, inputs, tools, Image { closure, layout })?);
        }
    }
    Ok(Json::Array(measurements))
}

/// The path of the consumer of `closure`.
fn consumer_path(inputs: &Inputs<'_>, closure: Closure) -> Result<String, RunError> {
    let (name, location) = closure.consumer();
    path_text(&inputs.source.join(name), location)
}

/// The tools beside the compiler of `inputs`, and the shared flags.
fn toolchain(inputs: &Inputs<'_>) -> Result<Toolchain, RunError> {
    let mut target = Vec::new();
    target.extend(TARGET_FLAGS.map(String::from));
    target.push(format!("-mfloat-abi={}", inputs.abi.name()));
    target.push(String::from(SECURE_FLAG));
    let mut flags = target.clone();
    flags.extend(GENERATION_FLAGS.map(String::from));
    flags.push(format!("-I{}", path_text(&inputs.include, Location::Include)?));
    Ok(Toolchain {
        archive: path_text(&inputs.archive, Location::Archive)?,
        compiler: path_text(&inputs.compiler, Location::Compiler)?,
        flags,
        nm: sibling(&inputs.compiler, "arm-none-eabi-nm")?,
        objdump: sibling(&inputs.compiler, "arm-none-eabi-objdump")?,
        target,
    })
}

/// The path of the tool `name` in the directory of `compiler`.
fn sibling(compiler: &Path, name: &str) -> Result<String, RunError> {
    path_text(&compiler.with_file_name(name), Location::Compiler)
}

/// The first line that `program --version` prints.
fn version(shell: &mut Shell<'_>, program: &str) -> Result<String, RunError> {
    let printed = shell.run(CommandLine::new(program, &["--version"]))?;
    text::first_line(&printed).map(String::from).ok_or(RunError::EmptyOutput)
}

/// Compiles the support code of the freestanding target.
fn compile_support(
    shell: &mut Shell<'_>,
    inputs: &Inputs<'_>,
    tools: &Toolchain,
) -> Result<(), RunError> {
    let compiler = sibling(&inputs.compiler, "arm-none-eabi-g++")?;
    let support = path_text(&inputs.source.join(SUPPORT), Location::Support)?;
    let mut command = CommandLine::new(&compiler, &[]);
    command.extend_from(&tools.flags);
    command.push_all(&["-std=c++17", "-fno-exceptions", "-fno-rtti", "-c", &support]);
    command.push_all(&["-o", SUPPORT_OBJECT]);
    let _: String = shell.run(command)?;
    Ok(())
}

/// The compile of a consumer without its input and output: the compiler, the shared flags, C11,
/// and the macro of `closure`.
fn compile_command(tools: &Toolchain, closure: Closure) -> CommandLine {
    let mut command = CommandLine::new(&tools.compiler, &[]);
    command.extend_from(&tools.flags);
    command.push_all(&["-std=c11"]);
    command.push_all(closure.definition().as_slice());
    command
}

/// Links `image` from the object of its consumer, checks it, and returns its measurement.
fn link(
    shell: &mut Shell<'_>,
    inputs: &Inputs<'_>,
    tools: &Toolchain,
    image: Image,
) -> Result<Json, RunError> {
    let elf = format!("{image}.elf");
    let mut command = CommandLine::new(&tools.compiler, &[]);
    command.extend_from(&tools.target);
    let map_flag = format!("-Wl,-Map,{image}.map");
    command.push_all(&["-nostdlib", "-Wl,--gc-sections", image.closure.entry(), &map_flag]);
    command.push_all(image.layout.flags());
    command.push_all(&[PROBE_OBJECT, SUPPORT_OBJECT, &tools.archive, "-lgcc", "-o", &elf]);
    let _: String = shell.run(command)?;
    let undefined = shell.run(CommandLine::new(&tools.nm, &["-u", &elf]))?;
    check_undefined(&undefined, image)?;
    let section_text = shell.run(CommandLine::new(&tools.objdump, &["-h", &elf]))?;
    let sections = link_map::allocated_sections(&section_text)?;
    let map_path = shell.directory().join(format!("{image}.map"));
    let map_text = command::read_text(&map_path, Location::LinkerMap)?;
    let contributions = link_map::input_sections(&map_text, &sections)?;
    let mut preprocess = compile_command(tools, image.closure);
    preprocess.push_all(&["-E", "-P", &consumer_path(inputs, image.closure)?]);
    let roots_text = shell.run(preprocess)?;
    let extent = Extent::of(&sections, image)?;
    let elf_digest = digest(&shell.directory().join(&elf), Location::Image)?;
    let map = retain(&inputs.evidence, &format!("{image}.map.txt"), &map_text)?;
    let table_name = format!("{image}-sections.txt");
    let table = retain(&inputs.evidence, &table_name, &section_text)?;
    let mut measurement: Members = Vec::new();
    measurement.push(member("closure", text_json(image.closure.name())));
    measurement.push(member("layout", text_json(image.layout.name())));
    push_roots(&mut measurement, &roots_text)?;
    measurement.push(member("sections", sections_json(&sections)));
    push_extent(&mut measurement, &extent)?;
    measurement.push(member("static_storage_bytes", Json::Integer(static_storage(&sections)?)));
    measurement.push(member("elf_sha256", elf_digest));
    measurement.push(member("undefined_symbols", Json::Array(Vec::new())));
    measurement.push(member("inputs", contributions_json(&contributions)));
    measurement.push(member("map", map));
    measurement.push(member("section_table", table));
    Ok(Json::Object(measurement))
}

/// Checks that `undefined`, what `nm -u` prints for `image`, lists no symbol.
fn check_undefined(undefined: &str, image: Image) -> Result<(), RunError> {
    if !text::strip(undefined).is_empty() {
        return Err(RunError::UndefinedSymbols(image));
    }
    Ok(())
}

/// Appends the `roots` and `root_count` members of the preprocessed consumer `roots_text`.
fn push_roots(measurement: &mut Members, roots_text: &str) -> Result<(), RunError> {
    let mut roots = Vec::new();
    roots.extend(root_names(roots_text).map(text_json));
    let Ok(count) = i128::try_from(roots.len()) else { return Err(RunError::AddressOverflow) };
    measurement.push(member("roots", Json::Array(roots)));
    measurement.push(member("root_count", Json::Integer(count)));
    Ok(())
}

/// Appends the members of a measurement that `extent` determines.
fn push_extent(measurement: &mut Members, extent: &Extent) -> Result<(), RunError> {
    let span = extent.end.checked_sub(extent.start).ok_or(RunError::AddressOverflow)?;
    let alignment = span.checked_sub(extent.total).ok_or(RunError::AddressOverflow)?;
    measurement.push(member("allocated_section_bytes", Json::Integer(extent.total)));
    measurement.push(member("address_span_bytes", Json::Integer(span)));
    measurement.push(member("inter_section_alignment_bytes", Json::Integer(alignment)));
    Ok(())
}

/// The bytes of the `.data` and `.bss` sections of `sections`, those absent counted as zero.
fn static_storage(sections: &Sections) -> Result<i128, RunError> {
    let mut total: i128 = 0;
    for name in [".data", ".bss"] {
        for (_, section) in sections.iter().filter(|entry| entry.0 == name) {
            total =
                total.checked_add(i128::from(section.bytes)).ok_or(RunError::AddressOverflow)?;
        }
    }
    Ok(total)
}

/// The names of the C interface functions that the preprocessed consumer `text` casts to its
/// `Function` type, in order: the Python pattern `\(Function\)(bittensor_metal_\w+)`.
fn root_names(text: &str) -> impl Iterator<Item = &str> {
    text.split(ROOT_CAST).skip(1).filter_map(root_name)
}

/// The function name at the start of `after_cast`, the text after one cast.
fn root_name(after_cast: &str) -> Option<&str> {
    let end = after_cast.bytes().take_while(|&byte| is_word(byte)).count();
    let name = after_cast.get(..end)?;
    let has_suffix = name.len() > ROOT_PREFIX.len();
    if has_suffix && name.starts_with(ROOT_PREFIX) { Some(name) } else { None }
}

/// Whether `byte` belongs to a C identifier.
const fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// The `sections` member of a measurement.
fn sections_json(sections: &Sections) -> Json {
    let mut members: Members = Vec::new();
    for (name, section) in sections {
        members.push((name.clone(), section_json(section)));
    }
    Json::Object(members)
}

/// One allocated section as the report writes it.
fn section_json(section: &Section) -> Json {
    let fields = [
        ("bytes", integer(section.bytes)),
        ("address", integer(section.address)),
        ("load_address", integer(section.load_address)),
        ("alignment", integer(section.alignment)),
    ];
    object(fields)
}

/// The `inputs` member of a measurement.
fn contributions_json(contributions: &[Contribution<'_>]) -> Json {
    let mut rows = Vec::new();
    for contribution in contributions {
        let fields = [
            ("output", Json::Text(String::from(contribution.output))),
            ("section", Json::Text(String::from(contribution.section))),
            ("address", integer(contribution.address)),
            ("bytes", integer(contribution.bytes)),
            ("origin", Json::Text(String::from(contribution.origin))),
        ];
        rows.push(object(fields));
    }
    Json::Array(rows)
}

/// The digests of the consumers, the support code and the source files of this program.
fn input_digests(inputs: &Inputs<'_>) -> Result<Json, RunError> {
    let consumers = [
        (SIGNING_CLOSURES, Location::SigningClosures),
        (RETAINED_CONSUMER, Location::RetainedConsumer),
        (SUPPORT, Location::Support),
    ];
    let mut members: Members = Vec::new();
    for (name, location) in consumers {
        members.push(member(name, digest(&inputs.source.join(name), location)?));
    }
    for (name, path) in inputs.tool_sources {
        members.push((name.clone(), digest(path, Location::ToolSource)?));
    }
    Ok(Json::Object(members))
}

/// Writes `contents` to the evidence file `name` of `evidence` and returns its path and digest.
///
/// The file is written beside its final name, synced, and then renamed over an earlier file of
/// that name, so a failed write leaves no partial evidence under it.
fn retain(evidence: &Path, name: &str, contents: &str) -> Result<Json, RunError> {
    let path = evidence.join(name);
    let staging = evidence.join(format!("{name}.partial"));
    write_synced(&staging, contents)
        .and_then(|()| fs::rename(&staging, &path))
        .map_err(|source| RunError::Write { location: Location::EvidenceFile, source })?;
    let retained = [
        ("path", Json::Text(path_text(&path, Location::EvidenceFile)?)),
        ("sha256", digest(&path, Location::EvidenceFile)?),
    ];
    Ok(object(retained))
}

/// Writes `contents` to the file at `path`, created or truncated, and syncs it to storage.
fn write_synced(path: &Path, contents: &str) -> io::Result<()> {
    let mut options = OpenOptions::new();
    let _: &mut OpenOptions = options.write(true).create(true).truncate(true);
    let mut file = options.open(path)?;
    file.write_all(contents.as_bytes())?;
    file.sync_all()
}

/// `path` resolved against `directory` with every symbolic link followed.
fn resolve(directory: &Path, path: &str) -> Result<PathBuf, RunError> {
    let resolved = directory.join(path).canonicalize();
    resolved.map_err(|source| RunError::Resolve { location: Location::Linker, source })
}

/// The digest of the file at `path`, which `location` names, as a report value.
fn digest(path: &Path, location: Location) -> Result<Json, RunError> {
    command::sha256(path, location).map(Json::Text)
}

/// `path`, which `location` names, as UTF-8 text, as the report and the command lines carry it.
pub(crate) fn path_text(path: &Path, location: Location) -> Result<String, RunError> {
    path.to_str().map(String::from).ok_or(RunError::NonUtf8Path(location))
}

/// A report member of `key` and `value`.
fn member(key: &str, value: Json) -> (String, Json) {
    (String::from(key), value)
}

/// A text value of `text`.
fn text_json(text: &str) -> Json {
    Json::Text(String::from(text))
}

/// An integer value of `number`.
fn integer(number: u64) -> Json {
    Json::Integer(i128::from(number))
}

/// An object of `fields`, in order.
fn object<const N: usize>(fields: [(&str, Json); N]) -> Json {
    let mut members: Members = Vec::new();
    members.extend(fields.map(|(key, value)| (String::from(key), value)));
    Json::Object(members)
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt as _;

    use super::*;

    /// The image of the base closure in the default layout.
    const BASE: Image = Image { closure: Closure::Baseline77, layout: Layout::Default };

    /// A section of `bytes` bytes at `address`.
    const fn section(address: u64, bytes: u64) -> Section {
        Section { address, alignment: 4, bytes, load_address: address }
    }

    /// The sections `entries`, in order.
    fn sections(entries: &[(&str, Section)]) -> Sections {
        let mut sections: Sections = Vec::new();
        sections.extend(entries.iter().map(|&(name, value)| (String::from(name), value)));
        sections
    }

    #[test]
    fn image_names_the_closure_and_the_layout() {
        let image = Image { closure: Closure::OrderRaw, layout: Layout::Ram };
        assert_eq!(format!("{image}"), "order_raw-ram");
        assert_eq!(format!("{BASE}"), "baseline77-default");
    }

    #[test]
    fn closures_select_their_consumer_and_entry() {
        assert_eq!(Closure::Baseline77.consumer(), (RETAINED_CONSUMER, Location::RetainedConsumer));
        assert_eq!(Closure::Baseline77.entry(), "-Wl,-e,qualification");
        assert_eq!(Closure::Keys.consumer(), (SIGNING_CLOSURES, Location::SigningClosures));
        assert_eq!(Closure::Keys.entry(), "-Wl,-e,footprint");
        assert_eq!(Closure::OrderRaw.definition(), Some("-DMEASURE_ORDER"));
        assert_eq!(Layout::Ram.flags(), ["-Wl,-Ttext=0x20000000"]);
        let none: &[&str] = &[];
        assert_eq!(Layout::Default.flags(), none);
    }

    #[test]
    fn root_names_lists_the_cast_interface_functions() {
        let text = "{(Function)bittensor_metal_a_b, (Function)bittensor_metal_, (Function)other,\n(Function)bittensor_metal_c};";
        let names: Vec<&str> = root_names(text).collect();
        assert_eq!(names, ["bittensor_metal_a_b", "bittensor_metal_c"]);
    }

    #[test]
    fn extent_spans_every_section() {
        let all = sections(&[(".text", section(0x100, 0x10)), (".bss", section(0x20, 0x8))]);
        let extent = Extent::of(&all, BASE).unwrap();
        assert_eq!(extent, Extent { end: 0x110, start: 0x20, total: 0x18 });
        let mut measurement: Members = Vec::new();
        push_extent(&mut measurement, &extent).unwrap();
        let values: Vec<(&str, &Json)> =
            measurement.iter().map(|(key, value)| (key.as_str(), value)).collect();
        assert_eq!(
            values,
            [
                ("allocated_section_bytes", &Json::Integer(0x18)),
                ("address_span_bytes", &Json::Integer(0xF0)),
                ("inter_section_alignment_bytes", &Json::Integer(0xD8)),
            ]
        );
    }

    #[test]
    fn extent_of_no_section_is_an_error() {
        let result = Extent::of(&sections(&[]), BASE);
        assert!(matches!(result, Err(RunError::NoAllocatedSection(BASE))));
    }

    #[test]
    fn static_storage_adds_data_and_bss() {
        let all = sections(&[(".text", section(0, 0x10)), (".bss", section(0x20, 0x8))]);
        assert_eq!(static_storage(&all).unwrap(), 8);
        let with_data = sections(&[(".data", section(0, 3)), (".bss", section(0x20, 0x8))]);
        assert_eq!(static_storage(&with_data).unwrap(), 11);
    }

    #[test]
    fn check_undefined_rejects_any_symbol() {
        assert!(matches!(check_undefined(" \n", BASE), Ok(())));
        let result = check_undefined("         U memcpy\n", BASE);
        assert!(matches!(result, Err(RunError::UndefinedSymbols(BASE))));
    }

    #[test]
    fn path_text_rejects_a_path_that_is_not_utf8() {
        let path = Path::new(OsStr::from_bytes(b"/tmp/\xFF"));
        let result = path_text(path, Location::Archive);
        assert!(matches!(result, Err(RunError::NonUtf8Path(Location::Archive))));
    }

    #[test]
    fn retain_reports_an_evidence_directory_that_does_not_exist() {
        let result = retain(Path::new("/nonexistent"), "a.txt", "a");
        assert!(matches!(
            result,
            Err(RunError::Write { location: Location::EvidenceFile, source: _ })
        ));
    }

    #[test]
    fn retain_writes_the_file_and_returns_its_path_and_digest() {
        let evidence = Path::new("/tmp/measure-test-retain");
        fs::create_dir_all(evidence).unwrap();
        let retained = retain(evidence, "a.txt", "").unwrap();
        let Json::Object(members) = retained else { panic!("retain returns an object") };
        let empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        assert_eq!(
            members.first().unwrap().1,
            Json::Text(String::from("/tmp/measure-test-retain/a.txt"))
        );
        assert_eq!(members[1].1, Json::Text(String::from(empty)));
        assert!(!evidence.join("a.txt.partial").exists());
        fs::remove_dir_all(evidence).unwrap();
    }

    #[test]
    fn version_requires_a_line() {
        let work = Path::new("/tmp/measure-test-version");
        fs::create_dir_all(work).unwrap();
        let mut shell = Shell::new(work, String::from("<work>"));
        let result = version(&mut shell, "/usr/bin/true");
        assert!(matches!(result, Err(RunError::EmptyOutput)));
        fs::remove_dir_all(work).unwrap();
    }

    #[test]
    fn resolve_reports_a_linker_that_does_not_exist() {
        let result = resolve(Path::new("/"), "nonexistent/ld");
        assert!(matches!(result, Err(RunError::Resolve { location: Location::Linker, source: _ })));
        assert_eq!(resolve(Path::new("/bin"), "./sh").unwrap(), PathBuf::from("/bin/sh"));
    }
}
