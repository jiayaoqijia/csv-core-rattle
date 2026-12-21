// Copyright 2026 The csv-core-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use std::time::Instant;

pub fn measure(mut f: impl FnMut()) -> u64 {
    let mut best = u64::MAX;
    let rounds = 20000;
    for _ in 0..9 {
        let start = Instant::now();
        for _ in 0..rounds { f(); }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    best / rounds
}

pub fn all() {
    for n in [1, 32, 256] {
        let row = vec![b"red".to_vec(), b"q,\"\n".repeat(n), b"".to_vec()];
        super::run(&row);
    }
}
