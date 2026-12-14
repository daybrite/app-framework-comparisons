//! Adapted from Reply’s LocalEmailsDataProvider and LocalAccountsDataProvider.
// Copyright 2022 The Android Open Source Project
// SPDX-License-Identifier: Apache-2.0
use super::res::{images, str};
use day::prelude::*;
use std::hash::{BuildHasher, RandomState};

#[derive(Clone, Copy)]
pub struct Message {
    pub name: fn() -> LocalizedText,
    pub sender: fn() -> LocalizedText,
    pub subject: fn() -> LocalizedText,
    pub body: fn() -> LocalizedText,
    pub time: fn() -> LocalizedText,
    pub avatar: fn() -> ImageName,
}

pub const MAIL: [Message; 12] = [
    Message {
        name: str::mail_0_name,
        sender: str::mail_0_full,
        subject: str::mail_0_subject,
        body: str::mail_0_body,
        time: str::mail_0_time,
        avatar: || images::avatar_express,
    },
    Message {
        name: str::mail_1_name,
        sender: str::mail_1_full,
        subject: str::mail_1_subject,
        body: str::mail_1_body,
        time: str::mail_1_time,
        avatar: || images::avatar_5,
    },
    Message {
        name: str::mail_2_name,
        sender: str::mail_2_full,
        subject: str::mail_2_subject,
        body: str::mail_2_body,
        time: str::mail_2_time,
        avatar: || images::avatar_3,
    },
    Message {
        name: str::mail_3_name,
        sender: str::mail_3_full,
        subject: str::mail_3_subject,
        body: str::mail_3_body,
        time: str::mail_3_time,
        avatar: || images::avatar_7,
    },
    Message {
        name: str::mail_4_name,
        sender: str::mail_4_full,
        subject: str::mail_4_subject,
        body: str::mail_4_body,
        time: str::mail_4_time,
        avatar: || images::avatar_8,
    },
    Message {
        name: str::mail_5_name,
        sender: str::mail_5_full,
        subject: str::mail_5_subject,
        body: str::mail_5_body,
        time: str::mail_5_time,
        avatar: || images::avatar_4,
    },
    Message {
        name: str::mail_6_name,
        sender: str::mail_6_full,
        subject: str::mail_6_subject,
        body: str::mail_6_body,
        time: str::mail_6_time,
        avatar: || images::avatar_2,
    },
    Message {
        name: str::mail_7_name,
        sender: str::mail_7_full,
        subject: str::mail_7_subject,
        body: str::mail_7_body,
        time: str::mail_7_time,
        avatar: || images::avatar_express,
    },
    Message {
        name: str::mail_8_name,
        sender: str::mail_8_full,
        subject: str::mail_8_subject,
        body: str::mail_8_body,
        time: str::mail_8_time,
        avatar: || images::avatar_4,
    },
    Message {
        name: str::mail_9_name,
        sender: str::mail_9_full,
        subject: str::mail_9_subject,
        body: str::mail_9_body,
        time: str::mail_9_time,
        avatar: || images::avatar_2,
    },
    Message {
        name: str::mail_10_name,
        sender: str::mail_10_full,
        subject: str::mail_10_subject,
        body: str::mail_10_body,
        time: str::mail_10_time,
        avatar: || images::avatar_3,
    },
    Message {
        name: str::mail_11_name,
        sender: str::mail_11_full,
        subject: str::mail_11_subject,
        body: str::mail_11_body,
        time: str::mail_11_time,
        avatar: || images::avatar_3,
    },
];

// Google's first thread keeps this order. All others use the same messages
// shuffled once per launch. A random hash key keeps each ordering stable
// across tab changes and changes in window size.
pub const FIRST_THREAD: [usize; 7] = [8, 5, 6, 7, 9, 1, 2];

pub fn threads() -> [[usize; 7]; MAIL.len()] {
    let random = RandomState::new();
    std::array::from_fn(|index| {
        let mut rows = FIRST_THREAD;
        if index != 0 {
            rows.sort_by_key(|id| random.hash_one((index, *id)));
        }
        rows
    })
}

fn matches(subject: &str, sender: &str, query: &str) -> bool {
    !query.is_empty()
        && (subject.to_lowercase().starts_with(query) || sender.to_lowercase().starts_with(query))
}

pub fn search(query: &str) -> Vec<usize> {
    let prefix = query.to_lowercase();
    MAIL.iter()
        .enumerate()
        .filter_map(|(id, m)| {
            matches(&(m.subject)().format(), &(m.sender)().format(), &prefix).then_some(id)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prefix_matches_subject_or_full_sender() {
        // Synthetic strings exercise the same case-insensitive prefix rule.
        assert!(matches("Example", "Some One", "exa"));
        assert!(matches("Example", "Some One", "some o"));
        assert!(!matches("Example", "Some One", "ample"));
        assert!(!matches("Example", "Some One", ""));
    }
    #[test]
    fn first_thread_stays_fixed_and_others_are_permutations() {
        let rows = threads();
        assert_eq!(rows[0], FIRST_THREAD);
        let mut sorted = FIRST_THREAD;
        sorted.sort();
        for mut row in rows {
            row.sort();
            assert_eq!(sorted, row);
            assert!(row.iter().all(|&id| id < MAIL.len()));
        }
    }
}
