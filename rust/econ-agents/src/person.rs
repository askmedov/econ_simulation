//! One person.

/// Farming, woodcutting, crafts, healing, teaching.
pub const TRADES: usize = 5;
pub const TRADE_NAMES: [&str; TRADES] = ["farming", "woodcutting", "crafts", "healing", "teaching"];

/// Nobody: no spouse, or a mother or father not known here.
pub const NOBODY: u32 = 0;

/// How finely shares from 0 to 1 are kept: in 255ths or in 65,535ths.
pub const FINE: f32 = 65535.0;
pub const COARSE: f32 = 255.0;

/// A person, in 64 bytes: what a processor fetches from memory at once.
/// (About ten bytes are still free, for what deciding will need.)
///
/// Dates are in quarters since the start, before it if negative: a date
/// needn't be rewritten every quarter, as an age would.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C, align(64))]
pub struct Person {
    pub id: u32,
    pub mother: u32,
    pub father: u32,
    pub spouse: u32,
    pub born: i16,
    /// When they took up their trade. (A child's: when it will.)
    pub since: i16,
    /// Their home, by its number in their place.
    pub home: u16,
    /// 0 to 1, in 65,535ths.
    pub health: u16,
    /// What they are used to, by part of satisfaction, in 65,535ths.
    pub used_security: u16,
    pub used_family: u16,
    pub used_standing: u16,
    /// How satisfied they are, in 65,535ths. Worked out each quarter from its
    /// parts (in 255ths; health is a part too), never set.
    pub satisfaction: u16,
    pub provided: u8,
    pub security: u8,
    pub family: u8,
    pub standing: u8,
    /// Their trade, or for a child the one it will take up.
    pub trade: u8,
    /// Years taught.
    pub schooling: u8,
    pub female: bool,
    pub reads: bool,
    /// Children living.
    pub children: u8,
    /// For those who died lately, in 255ths; it fades.
    pub grief: u8,
    // Traits, 0 to 1 in 255ths. (Of these only thrift and ambition count
    // yet, in what satisfies a person.)
    /// How soon they make up their mind.
    pub decisiveness: u8,
    /// How much risk weighs with them.
    pub caution: u8,
    /// How far ahead they look.
    pub patience: u8,
    pub thrift: u8,
    /// To their place.
    pub attachment: u8,
    pub ambition: u8,
}

const _: () = assert!(std::mem::size_of::<Person>() == 64);

impl Person {
    /// Age in quarters.
    #[inline(always)]
    pub fn age(&self, quarter: i32) -> i32 {
        quarter - self.born as i32
    }

    pub fn years(&self, quarter: i32) -> i32 {
        self.age(quarter) / 4
    }

    pub fn traits(&self) -> [u8; 6] {
        [self.decisiveness, self.caution, self.patience, self.thrift, self.attachment, self.ambition]
    }

    pub fn set_traits(&mut self, traits: [u8; 6]) {
        [self.decisiveness, self.caution, self.patience, self.thrift, self.attachment, self.ambition] = traits;
    }
}
