// Copyright 2026 The fdt-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Trees, and how they become bytes.

pub struct Random {
    pub state: u64,
}

impl Random {
    pub fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    pub fn once_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }

    pub fn pick<T: Copy>(&mut self, all: &[T]) -> T {
        all[self.below(all.len())]
    }
}

#[derive(Clone, Default)]
pub struct Tree {
    pub name: String,
    pub properties: Vec<(String, Vec<u8>)>,
    pub children: Vec<Tree>,
}

impl Tree {
    pub fn named(name: &str) -> Tree {
        Tree { name: name.to_string(), ..Tree::default() }
    }

    pub fn with(mut self, name: &str, value: &[u8]) -> Tree {
        self.properties.push((name.to_string(), value.to_vec()));
        self
    }

    pub fn text(self, name: &str, value: &str) -> Tree {
        let value = [value.as_bytes(), b"\0"].concat();
        self.with(name, &value)
    }

    pub fn cells(self, name: &str, cells: &[u32]) -> Tree {
        let value: Vec<u8> = cells.iter().flat_map(|c| c.to_be_bytes()).collect();
        self.with(name, &value)
    }

    pub fn child(mut self, child: Tree) -> Tree {
        self.children.push(child);
        self
    }
}

/// How a tree is written.
#[derive(Clone, Default)]
pub struct Style {
    /// One NOP token at about every `nops`th place where one may be, or none for 0
    pub nops: usize,
    /// Each name once in the strings block
    pub shared: bool,
    /// The strings block before the structure block
    pub strings_first: bool,
    /// Bytes between the blocks
    pub gap: usize,
    /// Bytes after the tree
    pub after: usize,
    pub reservations: Vec<(u64, u64)>,
}

struct Writer<'a> {
    style: &'a Style,
    random: &'a mut Random,
    structure: Vec<u8>,
    strings: Vec<u8>,
    places: std::collections::HashMap<String, u32>,
}

impl Writer<'_> {
    fn word(&mut self, word: u32) {
        self.structure.extend_from_slice(&word.to_be_bytes());
    }

    fn pad(&mut self) {
        while self.structure.len() % 4 != 0 {
            self.structure.push(0);
        }
    }

    fn nop(&mut self) {
        while self.style.nops > 0 && self.random.once_in(self.style.nops) {
            self.word(4);
        }
    }

    fn place(&mut self, name: &str) -> u32 {
        if self.style.shared {
            if let Some(place) = self.places.get(name) {
                return *place;
            }
        }
        let place = self.strings.len() as u32;
        self.strings.extend_from_slice(name.as_bytes());
        self.strings.push(0);
        self.places.insert(name.to_string(), place);
        place
    }

    fn node(&mut self, tree: &Tree) {
        self.nop();
        self.word(1);
        self.structure.extend_from_slice(tree.name.as_bytes());
        self.structure.push(0);
        self.pad();
        for (name, value) in &tree.properties {
            self.nop();
            let place = self.place(name);
            self.word(3);
            self.word(value.len() as u32);
            self.word(place);
            self.structure.extend_from_slice(value);
            self.pad();
        }
        for child in &tree.children {
            self.node(child);
        }
        self.nop();
        self.word(2);
    }
}

pub fn write(tree: &Tree, style: &Style, random: &mut Random) -> Vec<u8> {
    let mut writer =
        Writer { style, random, structure: Vec::new(), strings: Vec::new(), places: Default::default() };
    writer.node(tree);
    writer.nop();
    writer.word(9);
    let (structure, strings) = (writer.structure, writer.strings);

    let mut out = vec![0; 40 + 8 * style.gap];
    let reserved = out.len();
    for (address, size) in style.reservations.iter().chain([&(0, 0)]) {
        out.extend_from_slice(&address.to_be_bytes());
        out.extend_from_slice(&size.to_be_bytes());
    }
    let mut at = [0; 2];
    for block in if style.strings_first { [1, 0] } else { [0, 1] } {
        out.resize(out.len().next_multiple_of(4) + 4 * style.gap, 0);
        at[block] = out.len();
        out.extend_from_slice(if block == 0 { &structure } else { &strings });
    }
    let total = out.len();
    let header = [
        0xd00dfeed, total, at[0], at[1], reserved, 17, 16, 0, strings.len(), structure.len(),
    ];
    for (i, word) in header.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&(*word as u32).to_be_bytes());
    }
    out.resize(total + style.after, 0xa5);
    out
}
