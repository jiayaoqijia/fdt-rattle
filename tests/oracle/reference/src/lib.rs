// Copyright 2026 The fdt-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! What fdt-rattle should answer, written a second time and in another way: everything goes by offsets into the
//! structure block, and each question reads all tokens again. It is slow and plain.

use std::vec::IntoIter;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FdtError {
    BadMagic,
    BufferTooSmall,
    BadVersion,
    BadBlocks,
}

impl std::fmt::Display for FdtError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            FdtError::BadMagic => "bad FDT magic value",
            FdtError::BufferTooSmall => "the given buffer was too small to contain a FDT header",
            FdtError::BadVersion => "the FDT has a version that can't be read",
            FdtError::BadBlocks => "a block of the FDT is out of bounds or not aligned",
        })
    }
}

#[derive(Clone)]
pub struct Fdt<'a> {
    total: usize,
    reserved: &'a [u8],
    structure: &'a [u8],
    strings: &'a [u8],
}

enum Token<'a> {
    Begin(&'a str),
    End,
    Prop(&'a [u8], usize),
    Nop,
    Finish,
}

fn be32(bytes: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().unwrap()) as usize)
}

fn be64(bytes: &[u8], at: usize) -> Option<usize> {
    Some(u64::from_be_bytes(bytes.get(at..at + 8)?.try_into().unwrap()) as usize)
}

fn c_str(bytes: &[u8], at: usize) -> Option<&str> {
    std::ffi::CStr::from_bytes_until_nul(bytes.get(at..)?).ok()?.to_str().ok()
}

fn trimmed(value: &[u8]) -> Option<&str> {
    std::str::from_utf8(value).ok().map(|s| s.trim_end_matches('\0'))
}

fn numbers(cells: usize, value: &[u8]) -> Vec<usize> {
    match cells {
        1 => value.chunks_exact(4).map(|c| be32(c, 0).unwrap()).collect(),
        2 => value.chunks_exact(8).map(|c| be64(c, 0).unwrap()).collect(),
        _ => Vec::new(),
    }
}

impl<'a> Fdt<'a> {
    pub fn new(data: &'a [u8]) -> Result<Fdt<'a>, FdtError> {
        let word = |i: usize| be32(data, 4 * i).unwrap();
        if data.len() < 40 {
            return Err(FdtError::BufferTooSmall);
        }
        if data[..4] != [0xd0, 0x0d, 0xfe, 0xed] {
            return Err(FdtError::BadMagic);
        }
        let total = word(1);
        if total > data.len() {
            return Err(FdtError::BufferTooSmall);
        }
        if word(5) < 17 || word(6) > 17 {
            return Err(FdtError::BadVersion);
        }
        let block = |from: usize, size: usize, align: usize| {
            if from < 40 || from % align != 0 || from + size > total {
                Err(FdtError::BadBlocks)
            } else {
                Ok(&data[from..from + size])
            }
        };
        block(word(4), 0, 8)?;
        Ok(Fdt {
            total,
            reserved: &data[word(4)..total],
            structure: block(word(2), word(9), 4)?,
            strings: block(word(3), word(8), 1)?,
        })
    }

    fn token(&self, at: usize) -> Option<(Token<'a>, usize)> {
        let next = at + 4;
        Some(match be32(self.structure, at)? {
            1 => {
                let name = c_str(self.structure, next)?;
                (Token::Begin(name), (next + name.len() + 1).next_multiple_of(4))
            }
            2 => (Token::End, next),
            3 => {
                let size = be32(self.structure, next)?;
                let name = be32(self.structure, next + 4)?;
                let value = self.structure.get(next + 8..next + 8 + size)?;
                (Token::Prop(value, name), (next + 8 + size).next_multiple_of(4))
            }
            4 => (Token::Nop, next),
            9 => (Token::Finish, next),
            _ => return None,
        })
    }

    fn past_properties(&self, mut at: usize) -> usize {
        while let Some((Token::Nop | Token::Prop(..), next)) = self.token(at) {
            at = next;
        }
        at
    }

    /// The nodes from here on, each with its depth, until as many end as have begun, and one more if `inside`.
    fn listed(&self, mut at: usize, inside: Option<usize>) -> Vec<(usize, FdtNode<'_, 'a>)> {
        let mut found = Vec::new();
        let mut bodies: Vec<usize> = inside.into_iter().collect();
        let first = bodies.len();
        loop {
            match self.token(at) {
                Some((Token::Nop, next)) => at = next,
                Some((Token::Begin(name), next)) => {
                    let parent = bodies.last().copied();
                    found.push((bodies.len() - first, FdtNode { name, tree: self, body: next, parent }));
                    bodies.push(next);
                    at = self.past_properties(next);
                }
                Some((Token::End, next)) => {
                    bodies.pop();
                    if bodies.is_empty() {
                        return found;
                    }
                    at = next;
                }
                _ => return found,
            }
        }
    }

    fn places(&self) -> Vec<(usize, FdtNode<'_, 'a>)> {
        self.listed(0, None)
    }

    pub fn is_well_formed(&self) -> bool {
        let Some(_) = self.reserved.chunks_exact(16).find(|entry| entry.iter().all(|b| *b == 0)) else {
            return false;
        };
        let (mut at, mut depth, mut roots) = (0, 0, 0);
        // Whether a property may come next
        let mut open = false;
        loop {
            match self.token(at) {
                Some((Token::Nop, next)) => at = next,
                Some((Token::Begin(_), next)) => {
                    if depth == 0 && roots > 0 {
                        return false;
                    }
                    roots += usize::from(depth == 0);
                    (at, depth, open) = (next, depth + 1, true);
                }
                Some((Token::Prop(_, name), next)) => {
                    if !open || c_str(self.strings, name).is_none() {
                        return false;
                    }
                    at = next;
                }
                Some((Token::End, next)) => {
                    if depth == 0 {
                        return false;
                    }
                    (at, depth, open) = (next, depth - 1, false);
                }
                Some((Token::Finish, next)) => {
                    return depth == 0 && roots == 1 && next == self.structure.len();
                }
                None => return false,
            }
        }
    }

    pub fn total_size(&self) -> usize {
        self.total
    }

    pub fn memory_reservations(&self) -> IntoIter<MemoryReservation> {
        let entries = self.reserved.chunks_exact(16);
        let all = entries.map(|it| MemoryReservation { address: be64(it, 0).unwrap(), size: be64(it, 8).unwrap() });
        all.take_while(|it| (it.address, it.size) != (0, 0)).collect::<Vec<_>>().into_iter()
    }

    pub fn strings(&self) -> IntoIter<&'a str> {
        let (mut all, mut at) = (Vec::new(), 0);
        while let Some(text) = c_str(self.strings, at) {
            all.push(text);
            at += text.len() + 1;
        }
        all.into_iter()
    }

    pub fn all_nodes_with_depth(&self) -> IntoIter<(usize, FdtNode<'_, 'a>)> {
        let mut all = self.places();
        for (_, node) in &mut all {
            if node.name.is_empty() {
                node.name = "/";
            }
        }
        all.into_iter()
    }

    pub fn all_nodes(&self) -> IntoIter<FdtNode<'_, 'a>> {
        self.all_nodes_with_depth().map(|it| it.1).collect::<Vec<_>>().into_iter()
    }

    pub fn find_all_nodes(&self, path: &str) -> IntoIter<FdtNode<'_, 'a>> {
        let parts: Vec<&str> = path.strip_suffix('/').unwrap_or(path).split('/').collect();
        let mut names: Vec<&str> = Vec::new();
        let mut found = Vec::new();
        for (depth, node) in self.places() {
            names.truncate(depth);
            names.push(node.name);
            let fits = |(part, name): (&&str, &&str)| match part.contains('@') {
                true => part == name,
                false => *part == name.split('@').next().unwrap(),
            };
            if names.len() == parts.len() && parts.iter().zip(&names).all(fits) {
                found.push(node);
            }
        }
        found.into_iter()
    }

    pub fn find_node(&self, path: &str) -> Option<FdtNode<'_, 'a>> {
        if let Some(node) = self.find_all_nodes(path).next() {
            return Some(node);
        }
        self.aliases()?.resolve_node(path)
    }

    pub fn find_compatible(&self, with: &[&str]) -> Option<FdtNode<'_, 'a>> {
        self.all_nodes().find(|node| node.compatible().is_some_and(|all| all.all().any(|it| with.contains(&it))))
    }

    pub fn find_phandle(&self, phandle: u32) -> Option<FdtNode<'_, 'a>> {
        self.all_nodes().find(|node| node.cell("phandle") == Some(phandle as usize))
    }

    pub fn root(&self) -> Option<Root<'_, 'a>> {
        Some(Root { node: self.find_node("/")? })
    }

    pub fn aliases(&self) -> Option<Aliases<'_, 'a>> {
        Some(Aliases { node: self.find_all_nodes("/aliases").next()? })
    }

    pub fn chosen(&self) -> Option<Chosen<'_, 'a>> {
        Some(Chosen { node: self.find_all_nodes("/chosen").next()? })
    }

    pub fn memory(&self) -> Option<Memory<'_, 'a>> {
        Some(Memory { node: self.find_node("/memory")? })
    }

    pub fn cpus(&self) -> IntoIter<Cpu<'_, 'a>> {
        let mut all = Vec::new();
        if let Some(parent) = self.find_node("/cpus") {
            for node in parent.children() {
                if node.name == "cpu" || node.name.starts_with("cpu@") {
                    all.push(Cpu { parent, node });
                }
            }
        }
        all.into_iter()
    }
}

#[derive(Clone, Copy)]
pub struct MemoryReservation {
    address: usize,
    size: usize,
}

impl MemoryReservation {
    pub fn address(&self) -> usize {
        self.address
    }

    pub fn size(&self) -> usize {
        self.size
    }
}

#[derive(Clone, Copy)]
pub struct FdtNode<'b, 'a> {
    pub name: &'a str,
    tree: &'b Fdt<'a>,
    body: usize,
    parent: Option<usize>,
}

#[derive(Clone, Copy)]
pub struct NodeProperty<'a> {
    pub name: &'a str,
    pub value: &'a [u8],
}

impl<'a> NodeProperty<'a> {
    pub fn as_usize(self) -> Option<usize> {
        match self.value.len() {
            4 => be32(self.value, 0),
            8 => be64(self.value, 0),
            _ => None,
        }
    }

    pub fn as_str(self) -> Option<&'a str> {
        trimmed(self.value)
    }
}

pub struct CellSizes {
    pub address_cells: usize,
    pub size_cells: usize,
}

pub struct MemoryRegion {
    pub starting_address: usize,
    pub size: Option<usize>,
}

pub struct RawReg<'a> {
    pub address: &'a [u8],
    pub size: &'a [u8],
}

impl<'b, 'a> FdtNode<'b, 'a> {
    pub fn name(self) -> &'a str {
        self.name
    }

    pub fn properties(self) -> IntoIter<NodeProperty<'a>> {
        let (mut all, mut at) = (Vec::new(), self.body);
        loop {
            match self.tree.token(at) {
                Some((Token::Nop, next)) => at = next,
                Some((Token::Prop(value, name), next)) => {
                    let Some(name) = c_str(self.tree.strings, name) else {
                        break;
                    };
                    all.push(NodeProperty { name, value });
                    at = next;
                }
                _ => break,
            }
        }
        all.into_iter()
    }

    pub fn property(self, name: &str) -> Option<NodeProperty<'a>> {
        self.properties().find(|it| it.name == name)
    }

    pub fn children(self) -> IntoIter<FdtNode<'b, 'a>> {
        let inside = self.tree.listed(self.tree.past_properties(self.body), Some(self.body));
        inside.into_iter().filter(|it| it.0 == 0).map(|it| it.1).collect::<Vec<_>>().into_iter()
    }

    fn cell(self, name: &str) -> Option<usize> {
        be32(self.property(name)?.value, 0)
    }

    fn above(self) -> Option<FdtNode<'b, 'a>> {
        Some(FdtNode { name: "", tree: self.tree, body: self.parent?, parent: None })
    }

    pub fn cell_sizes(self) -> CellSizes {
        CellSizes {
            address_cells: self.cell("#address-cells").unwrap_or(2),
            size_cells: self.cell("#size-cells").unwrap_or(1),
        }
    }

    fn sizes_above(self) -> CellSizes {
        match self.above() {
            Some(node) => node.cell_sizes(),
            None => CellSizes { address_cells: 2, size_cells: 1 },
        }
    }

    pub fn reg(self) -> Option<IntoIter<MemoryRegion>> {
        let (address, size) = (self.sizes_above().address_cells, self.sizes_above().size_cells);
        let value = self.property("reg")?.value;
        if address > 2 || size > 2 {
            return None;
        }
        let mut all = Vec::new();
        if address > 0 {
            for it in value.chunks_exact(4 * (address + size)) {
                all.push(MemoryRegion {
                    starting_address: numbers(address, &it[..4 * address])[0],
                    size: numbers(size, &it[4 * address..]).first().copied(),
                });
            }
        }
        Some(all.into_iter())
    }

    pub fn raw_reg(self) -> Option<IntoIter<RawReg<'a>>> {
        let (address, size) = (self.sizes_above().address_cells, self.sizes_above().size_cells);
        let value = self.property("reg")?.value;
        let mut all = Vec::new();
        if address + size > 0 {
            for it in value.chunks_exact(4 * (address + size)) {
                all.push(RawReg { address: &it[..4 * address], size: &it[4 * address..] });
            }
        }
        Some(all.into_iter())
    }

    pub fn compatible(self) -> Option<Compatible<'a>> {
        Some(Compatible { value: self.property("compatible")?.value })
    }

    pub fn interrupt_parent(self) -> Option<FdtNode<'b, 'a>> {
        self.tree.find_phandle(self.cell("interrupt-parent")? as u32)
    }

    pub fn interrupt_cells(self) -> Option<usize> {
        self.cell("#interrupt-cells")
    }

    pub fn interrupts(self) -> Option<IntoIter<usize>> {
        let parent = self.interrupt_parent().or(self.above())?;
        let count = parent.interrupt_cells()?;
        Some(numbers(count, self.property("interrupts")?.value).into_iter())
    }
}

#[derive(Clone, Copy)]
pub struct Compatible<'a> {
    value: &'a [u8],
}

impl<'a> Compatible<'a> {
    pub fn first(self) -> Option<&'a str> {
        self.all().next()
    }

    pub fn all(self) -> IntoIter<&'a str> {
        let mut parts: Vec<&[u8]> = self.value.split(|b| *b == 0).collect();
        if parts.last().is_some_and(|it| it.is_empty()) {
            parts.pop();
        }
        parts.into_iter().map_while(|it| std::str::from_utf8(it).ok()).collect::<Vec<_>>().into_iter()
    }
}

pub struct Root<'b, 'a> {
    node: FdtNode<'b, 'a>,
}

impl<'b, 'a> Root<'b, 'a> {
    pub fn model(self) -> Option<&'a str> {
        trimmed(self.node.property("model")?.value)
    }

    pub fn compatible(self) -> Option<Compatible<'a>> {
        self.node.compatible()
    }

    pub fn cell_sizes(self) -> CellSizes {
        self.node.cell_sizes()
    }
}

pub struct Aliases<'b, 'a> {
    node: FdtNode<'b, 'a>,
}

impl<'b, 'a> Aliases<'b, 'a> {
    pub fn resolve(self, alias: &str) -> Option<&'a str> {
        trimmed(self.node.property(alias)?.value)
    }

    pub fn resolve_node(self, alias: &str) -> Option<FdtNode<'b, 'a>> {
        let tree = self.node.tree;
        tree.find_all_nodes(self.resolve(alias)?).next()
    }

    pub fn all(self) -> IntoIter<(&'a str, &'a str)> {
        let all = self.node.properties().filter_map(|it| Some((it.name, trimmed(it.value)?)));
        all.collect::<Vec<_>>().into_iter()
    }
}

#[derive(Clone, Copy)]
pub struct Chosen<'b, 'a> {
    node: FdtNode<'b, 'a>,
}

impl<'b, 'a> Chosen<'b, 'a> {
    pub fn bootargs(self) -> Option<&'a str> {
        trimmed(self.node.property("bootargs")?.value)
    }

    fn console(self, name: &str) -> Option<FdtNode<'b, 'a>> {
        let path = trimmed(self.node.property(name)?.value)?;
        self.node.tree.find_node(path.split(':').next().unwrap())
    }

    pub fn stdout(self) -> Option<FdtNode<'b, 'a>> {
        self.console("stdout-path")
    }

    pub fn stdin(self) -> Option<FdtNode<'b, 'a>> {
        self.console("stdin-path").or_else(|| self.stdout())
    }
}

pub struct Memory<'b, 'a> {
    node: FdtNode<'b, 'a>,
}

pub struct MappedArea {
    pub effective_address: usize,
    pub physical_address: usize,
    pub size: usize,
}

impl<'b, 'a> Memory<'b, 'a> {
    pub fn regions(&self) -> IntoIter<MemoryRegion> {
        self.node.reg().unwrap_or_default()
    }

    pub fn initial_mapped_area(&self) -> Option<MappedArea> {
        let value = self.node.property("initial-mapped-area")?.value;
        Some(MappedArea {
            effective_address: be64(value, 0)?,
            physical_address: be64(value, 8)?,
            size: be32(value, 16)?,
        })
    }
}

#[derive(Clone, Copy)]
pub struct Cpu<'b, 'a> {
    parent: FdtNode<'b, 'a>,
    node: FdtNode<'b, 'a>,
}

#[derive(Clone, Copy)]
pub struct CpuIds<'a> {
    cells: usize,
    value: &'a [u8],
}

impl CpuIds<'_> {
    pub fn first(self) -> Option<usize> {
        self.all().next()
    }

    pub fn all(self) -> IntoIter<usize> {
        numbers(self.cells, self.value).into_iter()
    }
}

impl<'b, 'a> Cpu<'b, 'a> {
    pub fn ids(self) -> Option<CpuIds<'a>> {
        let value = self.node.property("reg")?.value;
        Some(CpuIds { cells: self.node.sizes_above().address_cells, value })
    }

    fn frequency(self, name: &str) -> Option<usize> {
        self.node.property(name).or(self.parent.property(name))?.as_usize()
    }

    pub fn clock_frequency(self) -> Option<usize> {
        self.frequency("clock-frequency")
    }

    pub fn timebase_frequency(self) -> Option<usize> {
        self.frequency("timebase-frequency")
    }
}

pub mod node {
    pub use crate::{FdtNode, MemoryRegion};
}
