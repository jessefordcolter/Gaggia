//! A set of fault codes (§5.3), as one bit per fault.

use proto::FaultCode;

/// A set of faults: those latched, or those whose condition is present.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FaultSet(u16);

impl FaultSet {
    /// No faults.
    pub const EMPTY: Self = Self(0);

    /// The set holding one fault.
    pub const fn of(fault: FaultCode) -> Self {
        Self(Self::bit(fault))
    }

    /// Bit `n` stands for F`n`; F01 (over-temperature)–F11 (pressure sensor fault) fit in a `u16`.
    const fn bit(fault: FaultCode) -> u16 {
        1 << fault as u8
    }

    /// Adds a fault.
    pub fn insert(&mut self, fault: FaultCode) {
        self.0 |= Self::bit(fault);
    }

    /// Whether the fault is in the set.
    pub const fn contains(self, fault: FaultCode) -> bool {
        self.0 & Self::bit(fault) != 0
    }

    /// Whether the set is empty.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Faults in either set.
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Faults in `self` and not in `other`.
    pub const fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    /// The faults in the set, in number order.
    pub fn iter(self) -> impl Iterator<Item = FaultCode> {
        FaultCode::ALL
            .into_iter()
            .filter(move |f| self.contains(*f))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_fault_has_its_own_bit() {
        let mut all = FaultSet::EMPTY;
        for fault in FaultCode::ALL {
            assert!(!all.contains(fault), "{fault:?} shares a bit");
            all.insert(fault);
        }
        assert!(all.iter().eq(FaultCode::ALL));
    }

    #[test]
    fn union_and_without_combine_sets() {
        let a = FaultSet::of(FaultCode::TcOpen);
        let b = FaultSet::of(FaultCode::OverPressure);
        let both = a.union(b);
        assert!(both.contains(FaultCode::TcOpen) && both.contains(FaultCode::OverPressure));
        assert_eq!(both.without(a), b);
        assert!(FaultSet::EMPTY.is_empty() && !both.is_empty());
    }

    #[test]
    fn a_fault_in_both_sets_stays_in_their_union() {
        // An exclusive-or would cancel it: a fault both detected and
        // reported in one step must still latch.
        let a = FaultSet::of(FaultCode::TcOpen);
        let both = a.union(FaultSet::of(FaultCode::OverPressure));
        assert_eq!(a.union(a), a);
        assert!(both.union(a).contains(FaultCode::TcOpen));
    }
}
