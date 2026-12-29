use coldplate_proto::aquaero4::{STATUS_REPORT_LEN, Status};
use coldplate_proto::checksum::report_checksum_is_valid;
use coldplate_proto::devices;

use crate::record::{Kind, Recording};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Field {
    pub at: usize,
    pub len: usize,
    pub step: usize,
    pub count: usize,
    pub only: &'static [u8],
}

impl Field {
    pub fn places(&self) -> impl Iterator<Item = usize> {
        let (at, step) = (self.at, self.step);
        (0..self.count).map(move |n| at + n * step)
    }
}

const fn field(at: usize, len: usize) -> Field {
    each(at, len, 0, 1)
}

const fn each(at: usize, len: usize, step: usize, count: usize) -> Field {
    Field {
        at,
        len,
        step,
        count,
        only: &[],
    }
}

const fn only(at: usize, value: &'static [u8]) -> Field {
    Field {
        only: value,
        ..field(at, value.len())
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Layout {
    pub kind: Kind,
    pub id: u8,
    pub lengths: &'static [usize],
    pub fields: &'static [Field],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Names {
    pub report: u8,
    pub outputs: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Slots {
    pub first: usize,
    pub count: usize,
    pub picture: Option<(usize, usize)>,
}

pub(crate) const NAME: usize = 24;

pub(crate) fn name_slots(len: usize) -> Option<Slots> {
    let (first, count, picture) = match len {
        1013 => (3, 42, None),
        773 => (3, 32, None),
        3091 => (1, 40, Some((961, 2128))),
        _ => return None,
    };
    Some(Slots {
        first,
        count,
        picture,
    })
}

pub(crate) fn name(slot: &[u8]) -> String {
    let text = slot.split(|&b| b == 0).next().unwrap_or_default();
    std::str::from_utf8(text).map_or_else(
        |_| text.iter().copied().map(char::from).collect(),
        str::to_owned,
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Withheld {
    pub kind: Kind,
    pub id: u8,
    pub why: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Family {
    pub key: &'static str,
    pub product: u16,
    pub status: Option<(Kind, u8)>,
    pub little: bool,
    pub firmware: Option<usize>,
    pub serial: Option<usize>,
    pub serial_size: usize,
    pub key_place: Option<(u8, usize, usize)>,
    pub settings: Option<u8>,
    pub names: Option<Names>,
    pub save: Option<(Kind, &'static [u8])>,
    pub commands: &'static [u8],
    pub withheld: &'static [Withheld],
    pub outputs: usize,
    pub rpm: Option<Field>,
    pub explained: &'static [Layout],
}

const SAVE: &[u8] = &[2, 0, 0, 0, 2, 0, 0, 0, 0, 0x34, 0xc6];
const STRUCTURE: Field = field(1, 2);

const NAMES: Names = Names {
    report: 8,
    outputs: false,
};
const OUTPUT_NAMES: Names = Names {
    outputs: true,
    ..NAMES
};

const BASE: Family = Family {
    key: "",
    product: 0,
    status: Some((Kind::Input, 1)),
    little: false,
    firmware: Some(0x0D),
    serial: Some(3),
    serial_size: 4,
    key_place: None,
    settings: None,
    names: Some(NAMES),
    save: None,
    commands: &[2],
    withheld: &[],
    outputs: 0,
    rpm: None,
    explained: &[],
};

const fn status(lengths: &'static [usize], fields: &'static [Field]) -> Layout {
    Layout {
        kind: Kind::Input,
        id: 1,
        lengths,
        fields,
    }
}

const fn feature(id: u8, fields: &'static [Field]) -> Layout {
    Layout {
        kind: Kind::Feature,
        id,
        lengths: &[],
        fields,
    }
}

const fn picture(id: u8) -> Withheld {
    Withheld {
        kind: Kind::Feature,
        id,
        why: "picture",
    }
}

const AQUAERO: Family = Family {
    key: "aquaero6",
    product: 0xf001,
    firmware: Some(0x0B),
    serial: Some(7),
    settings: Some(0x0B),
    names: None,
    commands: &[],
    withheld: &[
        Withheld {
            kind: Kind::Input,
            id: 0x0C,
            why: "name",
        },
        picture(8),
    ],
    outputs: 4,
    rpm: Some(each(0x167, 2, 12, 12)),
    explained: &[
        status(
            &[871, 903],
            &[
                field(0x01, 4),
                field(0x05, 2),
                field(0x07, 4),
                field(0x0B, 2),
                field(0x0D, 2),
                field(0x0F, 2),
                field(0x11, 8),
                field(0x65, 0x70),
                field(0xF9, 28),
                each(0x167, 12, 12, 12),
                each(0x1F7, 8, 8, 6),
                field(0x23F, 6),
                field(0x245, 6),
                each(0x2DF, 2, 2, 32),
                only(0x380, &[1]),
            ],
        ),
        feature(
            0x0B,
            &[
                field(0x01, 2),
                field(0x03, 4),
                each(0xDB, 2, 2, 8),
                each(0x10B, 2, 2, 4),
                each(0x15B, 7, 7, 4),
                each(0x177, 5, 5, 8),
                each(0x19F, 6, 6, 14),
                field(0x20B, 1),
                each(0x20C, 20, 20, 12),
                each(0x4FC, 6, 6, 16),
                each(0x55C, 2, 2, 32),
                each(0x59C, 14, 16, 8),
                each(0x61C, 68, 68, 4),
            ],
        ),
    ],
    ..BASE
};

const AQUAERO_4: Family = Family {
    key: "aquaero4",
    product: devices::AQUAERO_4,
    status: Some((Kind::Input, 0)),
    firmware: Some(0x202),
    serial: Some(0x208),
    names: None,
    commands: &[],
    outputs: 4,
    rpm: Some(each(0x1BA, 2, 2, 4)),
    explained: &[Layout {
        id: 0,
        ..status(
            &[STATUS_REPORT_LEN],
            &[
                field(0x000, 0x82),
                field(0x082, 13),
                field(0x08F, 6),
                each(0x0A1, 2, 2, 6),
                field(0x0AD, 9),
                field(0x0B7, 2),
                field(0x0BA, 0x12B - 0x0BA),
                field(0x12D, 2),
                field(0x175, 5),
                field(0x183, 1),
                each(0x195, 8, 24, 2),
                field(0x1B6, 4),
                each(0x1BA, 2, 2, 4),
                field(0x1C2, 2),
                each(0x1C4, 2, 2, 4),
                each(0x1CC, 2, 2, 6),
                field(0x1D8, 3),
                field(0x1F9, 6),
                field(0x200, 4),
                field(0x206, 2),
                field(0x208, 4),
                field(0x20C, 4),
            ],
        )
    }],
    ..BASE
};

const FLOW_USB: Family = Family {
    key: "highflow_usb",
    product: 0xf003,
    status: Some((Kind::Feature, 2)),
    little: true,
    firmware: Some(3),
    serial: Some(9),
    serial_size: 2,
    key_place: Some((2, 0x0B, 6)),
    names: None,
    commands: &[],
    explained: &[feature(
        2,
        &[
            field(0x03, 2),
            field(0x09, 2),
            field(0x11, 2),
            field(0x19, 4),
            field(0x23, 2),
            field(0x2B, 4),
        ],
    )],
    ..BASE
};

const fn named(key: &'static str, product: u16) -> Family {
    Family {
        key,
        product,
        status: None,
        firmware: None,
        serial: None,
        ..BASE
    }
}

pub(crate) static FAMILIES: &[Family] = &[
    Family {
        key: "octo",
        product: 0xf011,
        settings: Some(3),
        names: Some(OUTPUT_NAMES),
        save: Some((Kind::Output, SAVE)),
        outputs: 8,
        rpm: Some(each(0x7D + 8, 2, 13, 8)),
        explained: &[
            status(
                &[],
                &[
                    STRUCTURE,
                    field(0x03, 4),
                    only(0x07, &[0x03, 0xe8]),
                    field(0x0D, 2),
                    field(0x0F, 2),
                    field(0x14, 4),
                    field(0x18, 4),
                    field(0x1C, 4),
                    each(0x3D, 2, 2, 4),
                    each(0x45, 2, 2, 16),
                    each(0x65, 1, 1, 16),
                    field(0x75, 8),
                    each(0x7D, 13, 13, 8),
                    each(0xE5, 8, 8, 8),
                    each(0x125, 8, 8, 2),
                    field(0x137, 2),
                    field(0x13B, 2),
                ],
            ),
            feature(
                3,
                &[
                    STRUCTURE,
                    only(0x03, &[0x28]),
                    field(0x06, 4),
                    each(0x0A, 2, 2, 4),
                    each(0x12, 9, 9, 8),
                    each(0x5A, 17, 85, 8),
                    Field {
                        only: &[0, 1],
                        ..each(0x5A + 17, 2, 85, 8)
                    },
                    each(0x5A + 19, 66, 85, 8),
                    field(0x304, 3),
                    each(0x307, 70, 70, 12),
                    field(0x64F, 1),
                    field(0x650, 2),
                    each(0x652, 2, 2, 4),
                    field(0x65A, 2),
                    field(0x65C, 1),
                ],
            ),
            feature(8, &[STRUCTURE]),
        ],
        ..BASE
    },
    Family {
        key: "quadro",
        product: 0xf00d,
        settings: Some(3),
        names: Some(OUTPUT_NAMES),
        save: Some((Kind::Feature, SAVE)),
        outputs: 4,
        rpm: Some(each(0x70 + 8, 2, 13, 4)),
        explained: &[
            status(
                &[],
                &[
                    STRUCTURE,
                    field(0x03, 4),
                    field(0x0D, 2),
                    field(0x14, 4),
                    field(0x18, 4),
                    each(0x34, 2, 2, 4),
                    each(0x3C, 2, 2, 16),
                    each(0x5C, 1, 1, 16),
                    field(0x6C, 4),
                    each(0x70, 13, 13, 4),
                ],
            ),
            status(&[220], &[each(0xA4, 8, 8, 4), field(0xDB, 1)]),
            feature(
                3,
                &[
                    STRUCTURE,
                    field(0x03, 1),
                    field(0x06, 4),
                    each(0x0A, 2, 2, 4),
                    each(0x12, 9, 9, 4),
                    each(0x36, 17, 85, 4),
                    Field {
                        only: &[0, 1],
                        ..each(0x36 + 17, 2, 85, 4)
                    },
                    each(0x36 + 19, 66, 85, 4),
                    field(0x18A, 3),
                    each(0x18D, 70, 70, 8),
                    field(0x3BD, 1),
                ],
            ),
            feature(8, &[STRUCTURE]),
        ],
        ..BASE
    },
    Family {
        key: "d5next",
        product: 0xf00e,
        settings: Some(3),
        save: Some((Kind::Feature, SAVE)),
        withheld: &[picture(0x0C)],
        outputs: 1,
        rpm: Some(each(0x5F + 8, 2, 13, 1)),
        explained: &[
            status(
                &[],
                &[
                    STRUCTURE,
                    field(0x03, 4),
                    field(0x0D, 2),
                    field(0x18, 4),
                    field(0x37, 4),
                    each(0x3F, 2, 2, 8),
                    field(0x57, 4),
                    each(0x5F, 10, 13, 2),
                    field(0x8B, 4),
                ],
            ),
            feature(
                3,
                &[
                    STRUCTURE,
                    field(0x06, 2),
                    field(0x09, 5),
                    field(0x12, 2),
                    field(0x18, 1),
                    each(0x19, 4, 4, 4),
                    field(0x29, 6),
                    each(0x2F, 9, 9, 2),
                    each(0x41, 85, 85, 2),
                    field(0xEB, 2),
                    field(0xED, 3),
                    each(0xF0, 70, 70, 8),
                    field(0x320, 7),
                ],
            ),
        ],
        ..BASE
    },
    Family {
        key: "highflow",
        product: 0xf012,
        settings: Some(3),
        save: Some((Kind::Output, SAVE)),
        withheld: &[picture(0x0C)],
        explained: &[
            status(
                &[],
                &[
                    STRUCTURE,
                    field(0x03, 4),
                    only(0x07, &[0x03, 0xe8]),
                    only(0x0B, &[0, 100]),
                    field(0x0D, 2),
                    field(0x14, 4),
                    only(0x2F, &[0x7f, 0xff]),
                    only(0x31, &[0x7f, 0xff]),
                    only(0x33, &[0x7f, 0xff]),
                    only(0x35, &[0x7f, 0xff]),
                    only(0x37, &[0x7f, 0xff]),
                    only(0x39, &[0x7f, 0xff]),
                    only(0x3B, &[0x7f, 0xff]),
                    only(0x3D, &[0x7f, 0xff]),
                    field(0x47, 6),
                    field(0x4F, 0x22),
                    field(0x74, 1),
                    field(0x79, 1),
                    field(0x94, 8),
                ],
            ),
            feature(
                3,
                &[
                    STRUCTURE,
                    field(0x03, 2),
                    field(0x06, 1),
                    field(0x09, 2),
                    field(0x0F, 2),
                    only(0x11, &[0x02, 0xbc, 0x02, 0x58]),
                    field(0x15, 1),
                    each(0x16, 4, 4, 4),
                    field(0x27, 4),
                    field(0x2B, 6),
                    each(0x31, 2, 2, 10),
                    each(0x45, 2, 2, 10),
                    field(0x59, 1),
                    field(0x5B, 1),
                    each(0x5C, 70, 70, 8),
                    field(0x28D, 1),
                    field(0x290, 6),
                    field(0x297, 3),
                    field(0x29A, 2),
                    field(0x29D, 1),
                    each(0x29E, 2, 2, 4),
                    field(0x2A6, 1),
                    only(0x2A7, &[1]),
                ],
            ),
            feature(8, &[STRUCTURE]),
        ],
        ..BASE
    },
    AQUAERO,
    Family {
        key: "aquaero5",
        ..AQUAERO
    },
    Family {
        key: "leakshield",
        product: 0xf014,
        settings: Some(3),
        withheld: &[picture(5)],
        explained: &[status(
            &[],
            &[
                STRUCTURE,
                field(3, 4),
                only(7, &[0x03, 0xe8]),
                only(11, &[0, 100]),
                field(13, 2),
                only(15, &[0, 0]),
                field(20, 4),
                field(24, 4),
                field(101, 2),
                field(111, 2),
                field(265, 2),
                field(275, 2),
                field(279, 10),
                field(291, 6),
                field(305, 4),
                field(311, 4),
            ],
        )],
        ..BASE
    },
    Family {
        key: "vision",
        product: 0xf00c,
        settings: Some(3),
        withheld: &[picture(5)],
        explained: &[status(
            &[],
            &[
                STRUCTURE,
                field(0x03, 4),
                only(0x07, &[0x03, 0xe8]),
                only(0x0B, &[0, 100]),
                field(0x0D, 2),
                only(0x0F, &[0, 0]),
                field(0x14, 4),
                each(0x35, 4, 10, 20),
            ],
        )],
        ..BASE
    },
    Family {
        key: "farbwerk360",
        product: 0xf010,
        settings: Some(3),
        save: Some((Kind::Output, SAVE)),
        explained: &[
            status(
                &[],
                &[
                    STRUCTURE,
                    field(0x03, 4),
                    field(0x0D, 2),
                    each(0x32, 2, 2, 4),
                    each(0x3A, 2, 2, 16),
                ],
            ),
            feature(
                3,
                &[
                    STRUCTURE,
                    only(0x03, &[0x02, 0x00, 0xa9]),
                    each(0x08, 2, 2, 4),
                    field(0x10, 1),
                    each(0x13, 2, 70, 20),
                    Field {
                        only: &[0xf0, 0, 0],
                        ..each(0x15, 3, 70, 20)
                    },
                    each(0x18, 65, 70, 20),
                    each(0x58B, 3, 3, 20),
                ],
            ),
        ],
        ..BASE
    },
    Family {
        key: "farbwerk_usb",
        product: 0xf00a,
        firmware: Some(0x15),
        explained: &[status(
            &[],
            &[
                STRUCTURE,
                field(0x03, 4),
                field(0x15, 2),
                each(0x2F, 2, 2, 4),
                each(0x43, 6, 6, 4),
            ],
        )],
        ..BASE
    },
    Family {
        key: "aquastream",
        product: 0xf00b,
        outputs: 1,
        rpm: Some(each(0x47, 2, 0, 1)),
        explained: &[status(
            &[],
            &[
                STRUCTURE,
                field(0x03, 4),
                field(0x0D, 2),
                field(0x2D, 4),
                field(0x37, 2),
                field(0x3D, 2),
                field(0x41, 12),
                field(0x51, 8),
            ],
        )],
        ..BASE
    },
    Family {
        key: "aquastream_xt",
        product: 0xf0b6,
        status: Some((Kind::Feature, 4)),
        little: true,
        firmware: Some(0x32),
        serial: Some(0x3A),
        serial_size: 2,
        key_place: Some((4, 0x3C, 6)),
        names: None,
        settings: Some(6),
        save: Some((Kind::Feature, &[2, 5, 0, 0])),
        outputs: 1,
        explained: &[
            feature(
                4,
                &[
                    field(0x07, 16),
                    field(0x1B, 5),
                    field(0x32, 2),
                    field(0x3A, 2),
                    field(0x3C, 6),
                ],
            ),
            feature(
                6,
                &[
                    field(0x01, 3),
                    field(0x08, 2),
                    field(0x0E, 2),
                    field(0x12, 2),
                    field(0x16, 8),
                    field(0x1E, 15),
                    field(0x2F, 4),
                ],
            ),
        ],
        ..BASE
    },
    Family {
        key: "poweradjust3",
        product: 0xf0bd,
        status: Some((Kind::Feature, 3)),
        little: true,
        firmware: Some(0x21),
        serial: Some(0x27),
        serial_size: 2,
        key_place: Some((3, 0x29, 6)),
        names: None,
        settings: Some(4),
        commands: &[1],
        outputs: 1,
        rpm: Some(each(0x0B, 2, 0, 1)),
        explained: &[
            feature(
                3,
                &[
                    field(0x01, 13),
                    field(0x21, 2),
                    field(0x27, 2),
                    field(0x29, 6),
                ],
            ),
            feature(4, &[field(2, 1)]),
        ],
        ..BASE
    },
    FLOW_USB,
    Family {
        key: "mps",
        ..FLOW_USB
    },
    Family {
        key: "ampinel",
        product: 0xf015,
        firmware: None,
        explained: &[status(
            &[],
            &[
                STRUCTURE,
                field(0x03, 4),
                each(0x6F, 2, 2, 6),
                field(0xC7, 4),
                field(0xCF, 2),
                field(0xE1, 2),
            ],
        )],
        ..BASE
    },
    AQUAERO_4,
    named("aquaduct_ii_iii", devices::AQUADUCT_II_III),
    named("aquaduct_iv_v", devices::AQUADUCT_IV_V),
    named("tubemeter", devices::TUBEMETER),
];

pub(crate) static UNKNOWN: Family = Family {
    firmware: None,
    serial: None,
    ..BASE
};

fn whole_aquaero_4(report: &[u8]) -> bool {
    Status::parse(report).is_ok_and(|status| status.introduces())
}

const AQUAERO_5_HARDWARE: [u8; 2] = 5600u16.to_be_bytes();

pub(crate) fn lookup(product: u16, name: &str, status: Option<&[u8]>) -> &'static Family {
    let key = match product {
        0xf001 if status.and_then(|s| s.get(0x0F..0x11)) == Some(&AQUAERO_5_HARDWARE) => "aquaero5",
        0xf003 if name.to_ascii_lowercase().contains("mps") => "mps",
        _ => "",
    };
    FAMILIES
        .iter()
        .find(|f| f.key == key)
        .or_else(|| FAMILIES.iter().find(|f| f.product == product))
        .unwrap_or(&UNKNOWN)
}

pub(crate) fn of(recording: &Recording) -> &'static Family {
    lookup(
        recording.product,
        &recording.product_name,
        recording.stream.first().map(|(_, report)| &report[..]),
    )
}

impl Family {
    pub fn known(&self) -> bool {
        !self.key.is_empty()
    }

    pub fn word(&self, report: &[u8], at: usize) -> Option<u16> {
        let bytes = [*report.get(at)?, *report.get(at + 1)?];
        Some(if self.little {
            u16::from_le_bytes(bytes)
        } else {
            u16::from_be_bytes(bytes)
        })
    }

    pub fn speeds(&self, status: &[u8]) -> Vec<Option<u16>> {
        self.rpm.map_or_else(Vec::new, |rpm| {
            rpm.places()
                .map(|at| self.word(status, at).filter(|&v| v != 0xffff))
                .collect()
        })
    }

    pub fn is_status(&self, report: &[u8]) -> bool {
        self.answers(report) && (self.product != devices::AQUAERO_4 || whole_aquaero_4(report))
    }

    pub fn answers(&self, report: &[u8]) -> bool {
        self.status
            .is_some_and(|(_, id)| id == 0 || report.first() == Some(&id))
    }

    pub fn reads(&self, id: u8) -> bool {
        !self.commands.contains(&id)
    }

    pub fn sealed(&self, kind: Kind, id: u8, report: &[u8]) -> bool {
        let status = kind == Kind::Input || self.status == Some((kind, id));
        !status && report_checksum_is_valid(report)
    }

    pub fn explained(&self, kind: Kind, id: u8, report: &[u8]) -> Vec<bool> {
        let mut known = vec![false; report.len()];
        let mut mark = |at: usize, len: usize| {
            let end = (at + len).min(known.len());
            if at < end {
                known[at..end].fill(true);
            }
        };
        mark(0, 1);
        if self.sealed(kind, id, report) {
            mark(report.len() - 2, 2);
        }
        for layout in self.explained.iter().filter(|l| {
            (l.kind, l.id) == (kind, id)
                && (l.lengths.is_empty() || l.lengths.contains(&report.len()))
        }) {
            for field in layout.fields {
                for at in field.places() {
                    if field.only.is_empty() || report.get(at..at + field.len) == Some(field.only) {
                        mark(at, field.len);
                    }
                }
            }
        }
        known
    }
}

#[cfg(test)]
mod tests {
    use coldplate_proto::checksum::seal_report;
    use coldplate_proto::d5next::{SETTINGS_REPORT_LEN, Settings};
    use coldplate_proto::hid_descriptor::ReportKind;

    use super::*;

    #[test]
    fn every_known_product_has_one_entry_that_agrees_with_the_registry() {
        for known in &devices::KNOWN {
            let family = lookup(known.product_id, known.name, None);
            assert_eq!(family.product, known.product_id, "{}", known.name);
            assert_eq!(
                known.reports.status,
                family
                    .status
                    .map(|(_, id)| id)
                    .filter(|_| ![devices::VISION, devices::AQUAERO_4].contains(&known.product_id)),
                "{}",
                known.name
            );
            if known.reports.settings.is_some() {
                assert_eq!(known.reports.settings, family.settings, "{}", known.name);
            }
            if known.reports.names.is_some() {
                assert_eq!(known.reports.names, family.names.map(|n| n.report));
            }
            assert_eq!(
                known.reports.save.map(|kind| match kind {
                    ReportKind::Input => Kind::Input,
                    ReportKind::Output => Kind::Output,
                    ReportKind::Feature => Kind::Feature,
                }),
                family.save.map(|(kind, _)| kind),
                "{}",
                known.name
            );
        }
    }

    #[test]
    fn models_that_share_a_product_are_told_apart() {
        let mut status = vec![0; 871];
        assert_eq!(lookup(0xf001, "", Some(&status)).key, "aquaero6");
        status[0x0F..0x11].copy_from_slice(&AQUAERO_5_HARDWARE);
        assert_eq!(lookup(0xf001, "", Some(&status)).key, "aquaero5");
        assert_eq!(lookup(0xf003, "mps flow 100", None).key, "mps");
        assert_eq!(lookup(0xf003, "high flow USB", None).key, "highflow_usb");
        assert!(!lookup(0x1234, "", None).known());
    }

    #[test]
    fn explained_fields_never_overlap_and_end_inside_their_report() {
        for (key, kind, id, len) in [
            ("octo", Kind::Input, 1, 327),
            ("octo", Kind::Feature, 3, 1631),
            ("octo", Kind::Feature, 8, 1013),
            ("quadro", Kind::Input, 1, 220),
            ("quadro", Kind::Feature, 3, 961),
            ("quadro", Kind::Feature, 8, 1013),
            ("d5next", Kind::Input, 1, 158),
            ("d5next", Kind::Feature, 3, 809),
            ("highflow", Kind::Input, 1, 164),
            ("highflow", Kind::Feature, 3, 682),
            ("highflow", Kind::Feature, 8, 773),
            ("aquaero6", Kind::Input, 1, 903),
            ("aquaero6", Kind::Feature, 11, 2707),
            ("leakshield", Kind::Input, 1, 820),
            ("vision", Kind::Input, 1, 272),
            ("farbwerk360", Kind::Input, 1, 182),
            ("farbwerk360", Kind::Feature, 3, 1666),
            ("farbwerk_usb", Kind::Input, 1, 139),
            ("aquastream", Kind::Input, 1, 104),
            ("aquastream_xt", Kind::Feature, 4, 66),
            ("aquastream_xt", Kind::Feature, 6, 51),
            ("poweradjust3", Kind::Feature, 3, 49),
            ("poweradjust3", Kind::Feature, 4, 46),
            ("aquaero4", Kind::Input, 0, STATUS_REPORT_LEN),
            ("highflow_usb", Kind::Feature, 2, 50),
            ("ampinel", Kind::Input, 1, 544),
        ] {
            let family = FAMILIES.iter().find(|f| f.key == key).unwrap();
            let mut seen = vec![false; len];
            seen[0] = id != 0;
            for layout in family.explained.iter().filter(|l| {
                (l.kind, l.id) == (kind, id) && (l.lengths.is_empty() || l.lengths.contains(&len))
            }) {
                for field in layout.fields {
                    for at in field.places() {
                        for (offset, taken) in seen[at..at + field.len].iter_mut().enumerate() {
                            assert!(!*taken, "{key} {id:02x} at {:#x}", at + offset);
                            *taken = true;
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn every_d5_next_setting_coldplate_knows_is_explained() {
        let mut report = vec![0; SETTINGS_REPORT_LEN];
        report[0] = 3;
        seal_report(&mut report);
        let settings = Settings::from_report(&report).unwrap();
        let explained = lookup(0xf00e, "", None).explained(Kind::Feature, 3, &report);
        for at in 1..SETTINGS_REPORT_LEN - 2 {
            let known = (0..8).any(|bit| {
                let mut other = report.clone();
                other[at] = 1 << bit;
                seal_report(&mut other);
                let other = Settings::from_report(&other).unwrap();
                settings.unexplained_differences(&other).is_empty()
            });
            assert!(explained[at] || !known, "{at:#x}");
        }
        assert!((0x29..0x2F).all(|at| explained[at]));
        for open in [0x03..0x06, 0x08..0x09, 0x0E..0x12, 0x14..0x18] {
            assert!(open.clone().all(|at| !explained[at]), "{open:#x?}");
        }
    }

    #[test]
    fn a_documented_constant_is_explained_only_with_its_value() {
        let octo = lookup(0xf011, "", None);
        let mut settings = vec![0; 1631];
        settings[3] = 0x28;
        assert!(octo.explained(Kind::Feature, 3, &settings)[3]);
        settings[3] = 0x29;
        assert!(!octo.explained(Kind::Feature, 3, &settings)[3]);
        assert!(!octo.explained(Kind::Feature, 3, &settings)[4]);
    }
}
