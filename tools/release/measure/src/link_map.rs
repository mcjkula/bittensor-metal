//! The allocated sections of a linked image, read from `objdump -h`, and the input sections that
//! fill them, read from the GNU linker map.

use crate::RunError;
use crate::text::{self, Lines};

/// Start of the line after which the GNU linker map lists the input sections.
const MAP_START: &str = "Linker script and memory map";

/// Prefix of a hexadecimal number in the linker map.
const HEX_PREFIX: &str = "0x";

/// Start of an input section line of the linker map.
const INPUT_PREFIX: &str = " .";

/// Start of a line of alignment padding in the linker map.
const FILL_PREFIX: &str = " *fill*";

/// Name of the contribution that a padding line describes.
const FILL_NAME: &str = "*fill*";

/// Origin of the contribution that a padding line describes.
const FILL_ORIGIN: &str = "linker alignment";

/// Flag of `objdump -h` that marks a section as allocated in memory.
const ALLOCATED_FLAG: &str = "ALLOC";

/// Prefix of the alignment column of `objdump -h`, a power of two.
const ALIGNMENT_PREFIX: &str = "2**";

/// Radix of the numbers of `objdump -h` and of the linker map.
const HEX_RADIX: u32 = 16;

/// An allocated output section of a linked image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Section {
    /// Address of the first byte.
    pub address: u64,
    /// Alignment of the address, in bytes.
    pub alignment: u64,
    /// Size in bytes.
    pub bytes: u64,
    /// Address from which the loader copies the section.
    pub load_address: u64,
}

impl Section {
    /// The address after the last byte.
    pub(crate) fn end(&self) -> Result<u64, RunError> {
        self.address.checked_add(self.bytes).ok_or(RunError::AddressOverflow)
    }

    /// Whether the `bytes` bytes at `address` lie inside the section.
    fn holds(&self, address: u64, bytes: u64) -> Result<bool, RunError> {
        let end = address.checked_add(bytes).ok_or(RunError::AddressOverflow)?;
        Ok(self.address <= address && end <= self.end()?)
    }
}

/// The allocated sections of an image by name, in the order of their first appearance.
pub(crate) type Sections = Vec<(String, Section)>;

/// One input section of the linker map inside an allocated output section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Contribution<'text> {
    /// Address of the first byte.
    pub address: u64,
    /// Size in bytes.
    pub bytes: u64,
    /// The object or archive member it comes from, as the map writes it.
    pub origin: &'text str,
    /// Name of the output section that holds it.
    pub output: &'text str,
    /// Name of the input section.
    pub section: &'text str,
}

/// The address, size and origin of an input section line of the linker map, as text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Placement<'text> {
    /// Hexadecimal digits of the address of the first byte.
    address: &'text str,
    /// Hexadecimal digits of the size in bytes.
    bytes: &'text str,
    /// The rest of the line.
    origin: &'text str,
}

/// The fields of a line separated by whitespace, each followed by at least one whitespace
/// character.
#[derive(Debug, Clone, Copy)]
struct Fields<'text> {
    /// The text after the fields taken so far, without its leading whitespace.
    rest: &'text str,
}

impl<'text> Fields<'text> {
    /// The next field, when whitespace follows it.
    fn next_field(&mut self) -> Option<&'text str> {
        let start = text::strip_space(self.rest);
        let end = start.find(text::is_space)?;
        let (field, after) = start.split_at_checked(end)?;
        self.rest = text::strip_space(after);
        Some(field)
    }
}

/// What one line of the linker map that the measurement reads holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MapLine<'text> {
    /// The name of an input section whose placement follows on the next line.
    Heading {
        /// The name.
        name: &'text str,
    },
    /// An input section, or alignment padding, and its placement.
    Input {
        /// The name of the input section, or `*fill*` for padding.
        name: &'text str,
        /// Where it lies.
        placement: Placement<'text>,
    },
}

/// The allocated sections with a nonzero size that `objdump -h` lists in `text`.
///
/// A section line counts when the line after it holds the `ALLOC` flag. A later line of the same
/// name replaces the earlier one in place.
pub(crate) fn allocated_sections(text: &str) -> Result<Sections, RunError> {
    let mut sections: Sections = Vec::new();
    let mut lines = Lines::new(text).peekable();
    // Bound: each pass consumes one line from `lines` until end of input.
    while let Some(line) = lines.next() {
        let Some((name, section)) = section_header(line)? else { continue };
        let allocated = lines.peek().is_some_and(|next| next.contains(ALLOCATED_FLAG));
        if allocated && section.bytes != 0 {
            insert(&mut sections, name, &section);
        }
    }
    Ok(sections)
}

/// Sets the section `name` of `sections` to `section`, in place when it is there already.
fn insert(sections: &mut Sections, name: &str, section: &Section) {
    match sections.iter_mut().find(|entry| entry.0 == name) {
        Some(entry) => entry.1 = *section,
        None => sections.push((String::from(name), *section)),
    }
}

/// The name and the section of a section line of `objdump -h`: an index, the name, the size, the
/// address, the load address, the file offset and the alignment.
///
/// This is the Python pattern
/// `\s*\d+\s+(\S+)\s+([0-9a-f]+)\s+([0-9a-f]+)\s+([0-9a-f]+)\s+[0-9a-f]+\s+2\*\*(\d+)`.
fn section_header(line: &str) -> Result<Option<(&str, Section)>, RunError> {
    let mut fields = Fields { rest: line };
    let Some(index) = fields.next_field() else { return Ok(None) };
    let Some(name) = fields.next_field() else { return Ok(None) };
    let Some(size) = fields.next_field() else { return Ok(None) };
    let Some(address) = fields.next_field() else { return Ok(None) };
    let Some(load_address) = fields.next_field() else { return Ok(None) };
    let Some(offset) = fields.next_field() else { return Ok(None) };
    let hex = [size, address, load_address, offset].iter().all(|field| is_hex(field));
    let Some(exponent) = fields.rest.strip_prefix(ALIGNMENT_PREFIX).map(leading_decimal) else {
        return Ok(None);
    };
    if !is_decimal(index) || !hex || exponent.is_empty() {
        return Ok(None);
    }
    let Ok(shift) = exponent.parse::<u32>() else { return Err(RunError::AddressOverflow) };
    let alignment = 1_u64.checked_shl(shift).ok_or(RunError::AddressOverflow)?;
    let section = Section {
        address: hex_number(address)?,
        alignment,
        bytes: hex_number(size)?,
        load_address: hex_number(load_address)?,
    };
    Ok(Some((name, section)))
}

/// The input sections of the linker map `text` that lie inside `sections`, each assigned to the
/// first output section that holds it.
pub(crate) fn input_sections<'text>(
    text: &'text str,
    sections: &'text Sections,
) -> Result<Vec<Contribution<'text>>, RunError> {
    let mut contributions = Vec::new();
    let mut inside = Vec::new();
    input_sections_into(text, sections, &mut contributions, &mut inside)?;
    Ok(contributions)
}

/// Parses the input sections of `text` into `contributions`, reusing `contributions` and the
/// reconciliation scratch `inside`.
fn input_sections_into<'text>(
    text: &'text str,
    sections: &'text Sections,
    contributions: &mut Vec<Contribution<'text>>,
    inside: &mut Vec<usize>,
) -> Result<(), RunError> {
    contributions.clear();
    let mut pending: Option<&str> = None;
    let map = Lines::new(text).skip_while(|line| !line.starts_with(MAP_START));
    for line in map {
        let (name, placement) = match classify(line, pending) {
            Some(MapLine::Heading { name }) => {
                pending = Some(name);
                continue;
            }
            Some(MapLine::Input { name, placement }) => (name, placement),
            None => continue,
        };
        pending = None;
        let address = hex_number(placement.address)?;
        let bytes = hex_number(placement.bytes)?;
        if bytes == 0 {
            continue;
        }
        if let Some(output) = holding_section(sections, address, bytes)? {
            contributions.push(Contribution {
                address,
                bytes,
                origin: placement.origin,
                output,
                section: name,
            });
        }
    }
    reconcile(sections, contributions, inside)
}

/// What `line` holds, when the line before it named the input section `pending` without its
/// placement, or `None` when the measurement does not read it.
///
/// The cases are tried in the order of the Python loop: a named input section, a name alone, a
/// line of padding, and the placement of the pending name.
fn classify<'text>(line: &'text str, pending: Option<&'text str>) -> Option<MapLine<'text>> {
    match named_input(line) {
        Some((name, placement)) => Some(MapLine::Input { name, placement }),
        None if line.starts_with(INPUT_PREFIX) && line.split_ascii_whitespace().count() == 1 => {
            Some(MapLine::Heading { name: text::strip(line) })
        }
        None => match (fill(line), pending) {
            (Some(placement), _) => Some(MapLine::Input { name: FILL_NAME, placement }),
            (None, Some(name)) => {
                continued_input(line).map(|placement| MapLine::Input { name, placement })
            }
            (None, None) => None,
        },
    }
}

/// The name and the placement of an input section line that holds both: the Python pattern
/// ` (\..*?)\s+(0x[0-9a-f]+)\s+(0x[0-9a-f]+)\s+(.*)`.
///
/// The name is the shortest text after the space that the placement can follow.
fn named_input(line: &str) -> Option<(&str, Placement<'_>)> {
    let name_and_rest = line.strip_prefix(' ')?;
    let after_dot = name_and_rest.strip_prefix('.')?;
    for (offset, symbol) in after_dot.char_indices() {
        if !text::is_space(symbol) {
            continue;
        }
        let (name_tail, rest) = after_dot.split_at_checked(offset)?;
        if let Some(placement) = placement(rest) {
            let name = name_and_rest.get(..=name_tail.len())?;
            return Some((name, placement));
        }
    }
    None
}

/// The placement of a line that continues the input section named on the line before it: the
/// Python pattern `\s*(0x[0-9a-f]+)\s+(0x[0-9a-f]+)\s+(.*)`.
fn continued_input(line: &str) -> Option<Placement<'_>> {
    let (address, rest) = hex_field(text::strip_space(line))?;
    let (bytes, rest) = hex_field(required_space(rest)?)?;
    let origin = required_space(rest)?;
    Some(Placement { address, bytes, origin })
}

/// The placement of a line of alignment padding: the Python pattern
/// ` \*fill\*\s+(0x[0-9a-f]+)\s+(0x[0-9a-f]+)`.
fn fill(line: &str) -> Option<Placement<'_>> {
    let rest = required_space(line.strip_prefix(FILL_PREFIX)?)?;
    let (address, rest) = hex_field(rest)?;
    let (bytes, _) = hex_field(required_space(rest)?)?;
    Some(Placement { address, bytes, origin: FILL_ORIGIN })
}

/// The placement that follows an input section name: the Python pattern
/// `\s+(0x[0-9a-f]+)\s+(0x[0-9a-f]+)\s+(.*)`.
fn placement(rest: &str) -> Option<Placement<'_>> {
    if !rest.starts_with(text::is_space) {
        return None;
    }
    continued_input(rest)
}

/// `text` after its leading whitespace, of which there is at least one character.
fn required_space(text: &str) -> Option<&str> {
    let rest = text::strip_space(text);
    if rest.len() == text.len() {
        return None;
    }
    Some(rest)
}

/// The digits of a `0x` number at the start of `text`, and the text after them.
fn hex_field(text: &str) -> Option<(&str, &str)> {
    let digits = text.strip_prefix(HEX_PREFIX)?;
    let end = digits.bytes().take_while(|&byte| is_hex_digit(byte)).count();
    if end == 0 {
        return None;
    }
    digits.split_at_checked(end)
}

/// The first output section of `sections` that holds the `bytes` bytes at `address`.
fn holding_section(
    sections: &Sections,
    address: u64,
    bytes: u64,
) -> Result<Option<&str>, RunError> {
    for (name, section) in sections {
        if section.holds(address, bytes)? {
            return Ok(Some(name));
        }
    }
    Ok(None)
}

/// Checks that the contributions of each output section cover it exactly, from its first byte to
/// its last, in the order of their addresses.
fn reconcile(
    sections: &Sections,
    contributions: &[Contribution<'_>],
    inside: &mut Vec<usize>,
) -> Result<(), RunError> {
    for (name, section) in sections {
        inside.clear();
        for (index, contribution) in contributions.iter().enumerate() {
            if contribution.output == *name {
                inside.push(index);
            }
        }
        inside.sort_unstable_by_key(|&index| {
            contributions.get(index).map(|contribution| contribution.address).unwrap_or(0)
        });
        let mut position = section.address;
        for &index in inside.iter() {
            let Some(contribution) = contributions.get(index) else { continue };
            if contribution.address != position {
                return Err(RunError::InputAddressMismatch {
                    expected: position,
                    found: contribution.address,
                });
            }
            position = position.checked_add(contribution.bytes).ok_or(RunError::AddressOverflow)?;
        }
        let end = section.end()?;
        if position != end {
            return Err(RunError::SectionEndMismatch { expected: end, found: position });
        }
    }
    Ok(())
}

/// The value of hexadecimal `digits`.
const fn hex_number(digits: &str) -> Result<u64, RunError> {
    let Ok(value) = u64::from_str_radix(digits, HEX_RADIX) else {
        return Err(RunError::AddressOverflow);
    };
    Ok(value)
}

/// Whether `field` is a nonempty run of ASCII decimal digits.
fn is_decimal(field: &str) -> bool {
    !field.is_empty() && field.bytes().all(|byte| byte.is_ascii_digit())
}

/// Whether `field` is a nonempty run of lowercase hexadecimal digits.
fn is_hex(field: &str) -> bool {
    !field.is_empty() && field.bytes().all(is_hex_digit)
}

/// Whether `byte` is a digit of the class `[0-9a-f]`.
const fn is_hex_digit(byte: u8) -> bool {
    matches!(byte, b'0'..=b'9' | b'a'..=b'f')
}

/// The run of ASCII decimal digits at the start of `text`.
fn leading_decimal(text: &str) -> &str {
    let end = text.bytes().take_while(u8::is_ascii_digit).count();
    text.get(..end).unwrap_or(text)
}

#[cfg(test)]
mod tests {
    use allocators::{AllocationCounts, CountingSystem};

    use super::*;

    /// The section table of `objdump -h` for an image with three allocated sections.
    const SECTION_TABLE: &str = "
image.elf:     file format elf32-littlearm

Sections:
Idx Name          Size      VMA       LMA       File off  Algn
  0 .text         00000010  00001000  00001000  00001000  2**2
                  CONTENTS, ALLOC, LOAD, READONLY, CODE
  1 .rodata       00000008  00001010  00001010  00001010  2**3
                  CONTENTS, ALLOC, LOAD, READONLY, DATA
  2 .persistent   00000000  00001018  00001018  00001018  2**2
                  CONTENTS, ALLOC, LOAD, DATA
  3 .comment      00000046  00000000  00000000  00001018  2**0
                  CONTENTS, READONLY
  4 .bss          00000004  20000000  20000000  00000000  2**2
                  ALLOC
";

    /// A linker map whose inputs fill `.text` and `.rodata` of [`SECTION_TABLE`].
    const MAP: &str = " .text.before    0x00001000        0x10 ignored.o
Linker script and memory map

 .text.a        0x00001000        0x8 a.o
 *fill*         0x00001008        0x4 
 .text.long_name_that_wraps
                0x0000100c        0x4 /lib/b.a(b.o)
 .text.empty    0x00001010        0x0 c.o
 .rodata        0x00001010        0x8 d.o
 .comment       0x00000000        0x46 d.o
";

    /// The sections of [`SECTION_TABLE`] without `.bss`.
    fn sections() -> Sections {
        let mut sections = allocated_sections(SECTION_TABLE).unwrap();
        let _: (String, Section) = sections.pop().unwrap();
        sections
    }

    #[test]
    fn allocated_sections_keeps_allocated_sections_with_bytes() {
        let sections = allocated_sections(SECTION_TABLE).unwrap();
        let names: Vec<&str> = sections.iter().map(|entry| entry.0.as_str()).collect();
        assert_eq!(names, [".text", ".rodata", ".bss"]);
        let text = Section { address: 0x1000, alignment: 4, bytes: 0x10, load_address: 0x1000 };
        assert_eq!(sections.first().unwrap().1, text);
        assert_eq!(sections[1].1.alignment, 8);
    }

    #[test]
    fn allocated_sections_replaces_a_repeated_name_in_place() {
        let table = "  0 .a 00000001 00000000 00000000 00000000 2**0
                  ALLOC
  1 .b 00000001 00000001 00000001 00000000 2**0
                  ALLOC
  2 .a 00000002 00000002 00000002 00000000 2**0
                  ALLOC";
        let sections = allocated_sections(table).unwrap();
        let names: Vec<&str> = sections.iter().map(|entry| entry.0.as_str()).collect();
        assert_eq!(names, [".a", ".b"]);
        assert_eq!(sections.first().unwrap().1.bytes, 2);
    }

    #[test]
    fn allocated_sections_ignores_a_line_that_is_not_a_section() {
        let table =
            "  0 .a 0000000g 00000000 00000000 00000000 2**0\n  ALLOC\n  x .b 1 1 1 1 2**0\n ALLOC";
        assert_eq!(allocated_sections(table).unwrap().as_slice(), []);
    }

    #[test]
    fn allocated_sections_rejects_a_size_beyond_64_bits() {
        let table = "  0 .a 10000000000000000 00000000 00000000 00000000 2**0\n  ALLOC";
        let result = allocated_sections(table);
        assert!(matches!(result, Err(RunError::AddressOverflow)));
        let alignment = "  0 .a 00000001 00000000 00000000 00000000 2**64\n  ALLOC";
        assert!(matches!(allocated_sections(alignment), Err(RunError::AddressOverflow)));
    }

    #[test]
    fn allocated_sections_reads_sizes_up_to_the_largest_u64() {
        let largest = "  0 .a ffffffffffffffff 00000001 00000000 00000000 2**63\n  ALLOC";
        let sections = allocated_sections(largest).unwrap();
        assert_eq!(sections[0].1.bytes, u64::MAX);
        assert_eq!(sections[0].1.alignment, 1 << 63_i32);
        assert!(matches!(sections[0].1.end(), Err(RunError::AddressOverflow)));
    }

    #[test]
    fn input_sections_reads_named_wrapped_and_padding_inputs() {
        let sections = sections();
        let contributions = input_sections(MAP, &sections).unwrap();
        let expected = [
            contribution(".text", ".text.a", 0x1000, 8, "a.o"),
            contribution(".text", "*fill*", 0x1008, 4, "linker alignment"),
            contribution(".text", ".text.long_name_that_wraps", 0x100C, 4, "/lib/b.a(b.o)"),
            contribution(".rodata", ".rodata", 0x1010, 8, "d.o"),
        ];
        assert_eq!(contributions.as_slice(), expected.as_slice());
    }

    #[test]
    fn input_sections_reads_a_wrapped_name_that_contains_0x() {
        let map = "Linker script and memory map

 .text._ZN6shield4aead8chacha2010xor_stream
                0x00001000        0x10 /lib/s.a(s.o)
 .rodata        0x00001010        0x8 d.o
";
        let sections = sections();
        let contributions = input_sections(map, &sections).unwrap();
        let section = ".text._ZN6shield4aead8chacha2010xor_stream";
        let expected = [
            contribution(".text", section, 0x1000, 16, "/lib/s.a(s.o)"),
            contribution(".rodata", ".rodata", 0x1010, 8, "d.o"),
        ];
        assert_eq!(contributions.as_slice(), expected.as_slice());
    }

    /// The contribution of `section` of `origin` to `output`.
    const fn contribution<'text>(
        output: &'text str,
        section: &'text str,
        address: u64,
        bytes: u64,
        origin: &'text str,
    ) -> Contribution<'text> {
        Contribution { address, bytes, origin, output, section }
    }

    #[test]
    fn input_sections_rejects_a_gap() {
        let map = MAP.replace(" *fill*         0x00001008        0x4 \n", "");
        let sections = sections();
        let result = input_sections(&map, &sections);
        assert!(matches!(
            result,
            Err(RunError::InputAddressMismatch { expected: 0x1008, found: 0x100C })
        ));
    }

    #[test]
    fn input_sections_rejects_inputs_short_of_the_end() {
        let map = MAP.replace(" .rodata        0x00001010        0x8 d.o\n", "");
        let sections = sections();
        let result = input_sections(&map, &sections);
        assert!(matches!(
            result,
            Err(RunError::SectionEndMismatch { expected: 0x1018, found: 0x1010 })
        ));
    }

    #[test]
    fn named_input_takes_the_shortest_name() {
        let (name, placement) = named_input(" .a b  0x10 0x2 c d").unwrap();
        assert_eq!(name, ".a b");
        assert_eq!(placement, Placement { address: "10", bytes: "2", origin: "c d" });
        assert_eq!(named_input(" .a 0x10 0x2"), None);
        assert_eq!(named_input(".a 0x10 0x2 c"), None);
    }

    #[test]
    fn classifying_map_lines_borrows_the_input_without_allocating() {
        assert_eq!(classify(" .text", None), Some(MapLine::Heading { name: ".text" }));
        let before = CountingSystem::counts();
        let named = classify(" .a 0x10 0x2 c.o", None);
        let continued = classify("   0x10  0x2  c.o", Some(".a"));
        let after = CountingSystem::counts();
        let expected = MapLine::Input {
            name: ".a",
            placement: Placement { address: "10", bytes: "2", origin: "c.o" },
        };
        assert_eq!(named, Some(expected));
        assert_eq!(continued, Some(expected));
        assert_eq!(after.since(before), AllocationCounts::ZERO);
    }

    #[test]
    fn parsing_input_sections_into_warmed_buffers_makes_zero_allocations() {
        let sections = sections();
        let mut contributions = Vec::new();
        let mut inside = Vec::new();
        input_sections_into(MAP, &sections, &mut contributions, &mut inside).unwrap();
        let before = CountingSystem::counts();
        input_sections_into(MAP, &sections, &mut contributions, &mut inside).unwrap();
        let header =
            section_header("  0 .text         00000010  00001000  00001000  00001000  2**2")
                .unwrap();
        let after = CountingSystem::counts();
        assert_eq!(contributions.len(), 4);
        assert!(header.is_some());
        assert_eq!(after.since(before), AllocationCounts::ZERO);
    }

    #[test]
    fn continued_input_needs_space_between_fields() {
        let placement = continued_input("   0x10  0x2  c").unwrap();
        assert_eq!(placement, Placement { address: "10", bytes: "2", origin: "c" });
        assert_eq!(continued_input("0x10x 0x2 c"), None);
        assert_eq!(continued_input("0x10 0x2"), None);
    }
}
