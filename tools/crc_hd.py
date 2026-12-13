#!/usr/bin/env python3
"""Hamming distance of a 16-bit CRC at a given data-word length (D-080).

The Hamming distance (HD) is the fewest flipped bits that can pass the CRC
undetected. It depends on the polynomial and on the data-word length (the
bits the CRC covers; the 16 CRC bits are added on top).

Method: an error pattern is undetected exactly when the XOR of its single-bit
syndromes (x^i mod g, one per flipped bit position) is zero. The script
searches for the smallest such pattern of 2, 3, 4 or 5 bits by syndrome
lookups, so it is exhaustive, not a sample. HD >= 6 is reported as 6.

Usage:
    python3 -I tools/crc_hd.py POLY BITS        HD at BITS data bits
    python3 -I tools/crc_hd.py POLY --max HD    longest data word with at least HD

POLY is in normal form (highest term implicit), e.g. 0xA2EB for Koopman 0xD175.
Standard library only.
"""
import itertools
import sys

CRC_BITS = 16
HD_CAP = 6  # the search stops here; 6 means "6 or more"
MAX_SEARCH_BITS = 1024  # upper bound for --max


def syndromes(poly, n):
    """x^i mod g for i in 0..n, as 16-bit integers."""
    s, out = 1, []
    for _ in range(n):
        out.append(s)
        s <<= 1
        if s & (1 << CRC_BITS):
            s ^= (1 << CRC_BITS) | poly
    return out


def hamming_distance(poly, data_bits):
    n = data_bits + CRC_BITS
    syn = syndromes(poly, n)
    # Weight 2: two positions with equal syndromes.
    if len(set(syn)) < n:
        return 2
    single = {v: i for i, v in enumerate(syn)}
    # Weight 3: s_i ^ s_j equals some third s_k.
    for i, j in itertools.combinations(range(n), 2):
        k = single.get(syn[i] ^ syn[j])
        if k is not None and k not in (i, j):
            return 3
    # Weight 4: two disjoint pairs with the same XOR. Pairs with equal XOR
    # are always disjoint here (all syndromes differ), so any repeat counts.
    pairs = {}
    for i, j in itertools.combinations(range(n), 2):
        v = syn[i] ^ syn[j]
        if v in pairs:
            return 4
        pairs[v] = [(i, j)]
    # Weight 5: a triple whose XOR equals a disjoint pair's XOR.
    for t in itertools.combinations(range(n), 3):
        v = syn[t[0]] ^ syn[t[1]] ^ syn[t[2]]
        for p in pairs.get(v, ()):
            if not set(p) & set(t):
                return 5
    return HD_CAP


def longest_with(poly, hd):
    """Largest data-word length with HD >= hd (HD never rises with length)."""
    lo, hi = 0, MAX_SEARCH_BITS
    while lo < hi:
        mid = (lo + hi + 1) // 2
        if hamming_distance(poly, mid) >= hd:
            lo = mid
        else:
            hi = mid - 1
    return lo


def main(argv):
    if len(argv) == 3 and argv[2] != "--max":
        poly, bits = int(argv[1], 16), int(argv[2])
        print(f"poly {poly:#06x}, {bits} data bits: HD {hamming_distance(poly, bits)}")
        return 0
    if len(argv) == 4 and argv[2] == "--max":
        poly, hd = int(argv[1], 16), int(argv[3])
        print(f"poly {poly:#06x}: HD >= {hd} up to {longest_with(poly, hd)} data bits")
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
