#[allow(unused)]
#[derive(PartialEq)]
pub enum AllocationStrategy {
    FirstFit,
    BestFit,
    WorstFit,
}

#[derive(Debug)]
pub struct Region {
    start: u128,
    end: u128,
    size: u128,
    owner: Option<String>,
}

#[allow(unused)]
pub struct Memory {
    regions: Vec<Region>,
    size: u128,
}

#[allow(unused)]
impl Memory {
    pub fn new(size: u128) -> Memory {
        Memory {
            regions: vec![Region {
                start: 0,
                end: size - 1,
                size,
                owner: None,
            }],
            size,
        }
    }
    pub fn request(
        &mut self,
        process_name: &str,
        size: u128,
        strategy: AllocationStrategy,
    ) -> Result<(), &str> {
        let mut suitable_regions = self
            .regions
            .iter_mut()
            .enumerate()
            .filter(|(_, r)| r.size >= size && r.owner.is_none());

        if let Some((idx, region)) = match strategy {
            AllocationStrategy::FirstFit => suitable_regions.next(),
            AllocationStrategy::BestFit => suitable_regions.min_by_key(|(_, r)| r.size),
            AllocationStrategy::WorstFit => suitable_regions.max_by_key(|(_, r)| r.size),
        } {
            if region.size == size {
                region.owner = Some(process_name.to_string());
                return Ok(());
            }
            let new_region = Region {
                start: region.start,
                end: region.start + size - 1,
                size,
                owner: Some(process_name.to_string()),
            };
            region.start += size;
            region.size -= size;
            self.regions.insert(idx, new_region);

            Ok(())
        } else {
            Err("Insufficient memory")
        }
    }

    pub fn release(&mut self, process_name: &str) {
        let indices = self
            .regions
            .iter_mut()
            .enumerate()
            .filter(|(_, r)| r.owner.as_ref().is_some_and(|o| o == process_name))
            .map(|(i, r)| {
                r.owner = None;

                i
            })
            .collect::<Vec<_>>();

        let mut indices_to_remove = vec![];

        for i in indices {
            let r_start = self.regions[i].start;
            let r_end = self.regions[i].end;
            let r_size = self.regions[i].size;

            if i + 1 < self.regions.len() {
                self.regions
                    .get(i + 1)
                    .is_some_and(|r| r.owner.is_none())
                    .then(|| {
                        indices_to_remove.push(i);
                        self.regions[i + 1].start = r_start;
                        self.regions[i + 1].size += r_size;
                    });
            }

            if i > 0 {
                self.regions
                    .get(i - 1)
                    .is_some_and(|r| r.owner.is_none())
                    .then(|| {
                        if indices_to_remove.contains(&i) {
                            indices_to_remove.push(i - 1);
                            self.regions[i + 1].start = self.regions[i - 1].start;
                            self.regions[i + 1].size += self.regions[i - 1].size;
                        } else {
                            indices_to_remove.push(i);
                            self.regions[i - 1].end = r_end;
                            self.regions[i - 1].size += r_size;
                        }
                    });
            }
        }

        for i in indices_to_remove {
            self.regions.remove(i);
        }
    }
    pub fn compact(&mut self) {
        let mut new_regions: Vec<Region> = vec![];
        let mut cursor = 0u128;
        self.regions
            .iter()
            .filter(|r| r.owner.is_some())
            .for_each(|r| {
                new_regions.push(Region {
                    start: cursor,
                    end: cursor + r.size - 1,
                    size: r.size,
                    owner: r.owner.clone(),
                });

                cursor += r.size;
            });

        if cursor < self.size {
            new_regions.push(Region {
                start: cursor,
                end: self.size - 1,
                size: self.size - cursor,
                owner: None,
            });
        }

        self.regions = new_regions;
    }

    pub fn status(&mut self) {
        let unused = "Unused".to_string();
        self.regions.iter().for_each(|r| {
            println!(
                "Addresses [{}:{}] {}",
                r.start,
                r.end,
                r.owner.as_ref().unwrap_or(&unused)
            )
        });
    }
}

#[allow(unused)]
macro_rules! mem_assert {
    ($mem:expr,
        $(
            $start:expr, $end:expr => $expected:tt
        ),* $(,)?
    ) => {{
        let _mem = &$mem;
        let mut _regions = _mem.regions.iter();

        $(
            let _start = $start;
            let _end = $end;

            let _region = _regions.next().expect("Expected another memory region");

            assert_eq!(_region.start, _start, "Wrong start");
            assert_eq!(_region.end, _end, "Wrong end");
            assert_eq!(_region.size, _end - _start + 1, "Wrong size");

            mem_assert!(@owner _region, $expected);
        )*

        assert!(_regions.next().is_none(), "Unexpected addiotional memory regions");
    }};

    (@owner $region:ident, UNUSED) => {
        assert!($region.owner.is_none(), "Expected an unallocated region");
    };

    (@owner $region:ident, $owner:expr) => {
        assert_eq!($region.owner.as_deref(), Some($owner), "Wrong region owner");
    };
}

#[test]
fn test_new() {
    let size = 1024;
    let mem = Memory::new(size);

    mem_assert!(mem,
        0, size-1 => UNUSED,
    );
}

#[test]
fn test_release() {
    let size = 1024;
    let mut mem = Memory::new(size);

    assert!(mem.request("P0", 100, AllocationStrategy::FirstFit).is_ok());
    assert!(mem.request("P1", 200, AllocationStrategy::FirstFit).is_ok());
    assert!(mem.request("P2", 300, AllocationStrategy::FirstFit).is_ok());
    assert!(mem.request("P3", 400, AllocationStrategy::FirstFit).is_ok());

    mem_assert!(mem,
        0, 99 => "P0",
        100, 299 => "P1",
        300, 599 => "P2",
        600, 999 => "P3",
        1000, size-1 => UNUSED,
    );

    mem.release("P1");

    mem_assert!(mem,
        0, 99 => "P0",
        100, 299 => UNUSED,
        300, 599 => "P2",
        600, 999 => "P3",
        1000, size-1 => UNUSED,
    );

    mem.release("P0");

    mem_assert!(mem,
        0, 299 => UNUSED,
        300, 599 => "P2",
        600, 999 => "P3",
        1000, size-1 => UNUSED,
    );

    mem.release("P2");

    mem_assert!(mem,
        0, 599 => UNUSED,
        600, 999 => "P3",
        1000, size-1 => UNUSED,
    );

    mem.release("P3");

    mem_assert!(mem,
        0, size-1 => UNUSED,
    );
}

#[test]
fn test_compact() {
    let size = 1000;
    let mut mem = Memory::new(size);

    let ps = vec!["P0", "P1", "P2", "P3", "P4"];

    for p in &ps {
        assert!(mem.request(p, 100, AllocationStrategy::FirstFit).is_ok());
    }

    mem.release(ps[1]);
    mem.release(ps[3]);

    mem_assert!(mem,
        0,   99  => (ps[0]),
        100, 199 => UNUSED,
        200, 299 => (ps[2]),
        300, 399 => UNUSED,
        400, 499 => (ps[4]),
        500, 999 => UNUSED,
    );

    mem.compact();

    mem_assert!(mem,
        0,   99  => (ps[0]),
        100, 199 => (ps[2]),
        200, 299 => (ps[4]),
        300, 999 => UNUSED,
    );

    assert!(mem.request("a", 12, AllocationStrategy::FirstFit).is_ok());
    assert!(mem.request("b", 13, AllocationStrategy::FirstFit).is_ok());
    assert!(mem.request("c", 14, AllocationStrategy::FirstFit).is_ok());
    assert!(mem.request("d", 15, AllocationStrategy::FirstFit).is_ok());
    assert!(mem.request("e", 16, AllocationStrategy::FirstFit).is_ok());
    assert!(mem.request("f", 17, AllocationStrategy::FirstFit).is_ok());

    mem.release("b");
    mem.release("d");
    mem.release("e");

    mem_assert!(mem,
        0,   99  => (ps[0]),
        100, 199 => (ps[2]),
        200, 299 => (ps[4]),
        300, 311 => "a",
        312, 324 => UNUSED,
        325, 338 => "c",
        339, 369 => UNUSED,
        370, 386 => "f",
        387, 999 => UNUSED,
    );

    mem.compact();

    mem_assert!(mem,
        0,   99  => (ps[0]),
        100, 199 => (ps[2]),
        200, 299 => (ps[4]),
        300, 311 => "a",
        312, 325 => "c",
        326, 342 => "f",
        343, 999 => UNUSED,
    );

    mem.release(ps[2]);
    mem.release(ps[4]);
    mem.release("a");
    mem.release("c");
    mem.compact();

    mem_assert!(mem,
        0,   99  => (ps[0]),
        100, 116 => "f",
        117, 999 => UNUSED,
    );

    mem.release("f");
    mem.compact();

    mem_assert!(mem,
        0,   99  => (ps[0]),
        100, 999 => UNUSED,
    );

    mem.release(ps[0]);

    mem_assert!(mem,
        0, 999 => UNUSED,
    );

    mem.compact();

    mem_assert!(mem,
        0, 999 => UNUSED,
    );
}

#[test]
fn test_first_fit() {
    let size = 1024;

    let mut mem = Memory::new(size);

    assert!(
        mem.request("P0", size + 1, AllocationStrategy::FirstFit)
            .is_err()
    );

    assert!(
        mem.request("P0", size, AllocationStrategy::FirstFit)
            .is_ok()
    );

    mem_assert!(mem,
        0, size-1 => "P0",
    );

    mem = Memory::new(size);

    assert!(mem.request("P0", 100, AllocationStrategy::FirstFit).is_ok());

    mem_assert!(mem,
        0, 99 => "P0",
        100, size-1 => UNUSED,
    );

    assert!(mem.request("P1", 42, AllocationStrategy::FirstFit).is_ok());

    mem_assert!(mem,
        0, 99 => "P0",
        100, 141 => "P1",
        142, size-1 => UNUSED,
    );

    assert!(
        mem.request("P2", size - 142 + 1, AllocationStrategy::FirstFit)
            .is_err()
    );
}

#[test]
fn test_best_fit() {
    let size = 1024;
    let mut mem = Memory::new(size);
    assert!(mem.request("a", 200, AllocationStrategy::BestFit).is_ok());
    assert!(mem.request("b", 100, AllocationStrategy::BestFit).is_ok());
    assert!(mem.request("c", 200, AllocationStrategy::BestFit).is_ok());
    assert!(mem.request("d", 20, AllocationStrategy::BestFit).is_ok());
    assert!(mem.request("e", 200, AllocationStrategy::BestFit).is_ok());

    mem.release("b");
    mem.release("d");

    assert!(mem.request("f", 10, AllocationStrategy::BestFit).is_ok());

    mem_assert!(mem,
        0, 199 => "a",
        200, 299 => UNUSED,
        300, 499 => "c",
        500, 509 => "f",
        510, 519 => UNUSED,
        520, 719 => "e",
        720, size-1 => UNUSED,
    );
}

#[test]
fn test_worst_fit() {
    let size = 1024;
    let mut mem = Memory::new(size);
    assert!(mem.request("a", 200, AllocationStrategy::BestFit).is_ok());
    assert!(mem.request("b", 20, AllocationStrategy::BestFit).is_ok());
    assert!(mem.request("c", 200, AllocationStrategy::BestFit).is_ok());
    assert!(mem.request("d", 100, AllocationStrategy::BestFit).is_ok());
    assert!(mem.request("e", 200, AllocationStrategy::BestFit).is_ok());

    mem.release("b");
    mem.release("d");

    assert!(mem.request("f", 10, AllocationStrategy::WorstFit).is_ok());

    mem_assert!(mem,
        0, 199 => "a",
        200, 219 => UNUSED,
        220, 419 => "c",
        420, 519 => UNUSED,
        520, 719 => "e",
        720, 729 => "f",
        730, size-1 => UNUSED,
    );

    assert!(
        mem.request("g", size - 730, AllocationStrategy::WorstFit)
            .is_ok()
    );
    assert!(mem.request("h", 10, AllocationStrategy::WorstFit).is_ok());

    mem_assert!(mem,
        0, 199 => "a",
        200, 219 => UNUSED,
        220, 419 => "c",
        420, 429 => "h",
        430, 519 => UNUSED,
        520, 719 => "e",
        720, 729 => "f",
        730, size-1 => "g",
    );
}
