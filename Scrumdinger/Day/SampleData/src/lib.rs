// Adapted from Apple's DailyScrum+Sample.swift and ThemeKit color sets.
// See ../SwiftUI/LICENSE/LICENSE.txt for Apple's copyright and MIT license.
pub struct Scrum {
    pub title: &'static str,
    pub attendees: &'static [&'static str],
    pub minutes: u8,
    pub rgb: u32,
}

// The SwiftData query sorts by title.
pub const SCRUMS: [Scrum; 3] = [
    Scrum {
        title: "App Dev",
        attendees: &["Katie", "Gray", "Euna", "Luis", "Darla"],
        minutes: 5,
        rgb: 0xff8b42,
    },
    Scrum {
        title: "Design",
        attendees: &["Cathy", "Daisy", "Simon", "Jonathan"],
        minutes: 10,
        rgb: 0xffdf4d,
    },
    Scrum {
        title: "Web Dev",
        attendees: &[
            "Chella",
            "Chris",
            "Christina",
            "Eden",
            "Karla",
            "Lindsey",
            "Aga",
            "Chad",
            "Jenn",
            "Sarah",
        ],
        minutes: 5,
        rgb: 0xff5e5e,
    },
];

// Day generates its own accessors. The other two apps share this catalog.
#[cfg(feature = "messages")]
#[fluent_static::message_bundle(
    resources = [("locales/en.ftl", "en")],
    default_language = "en"
)]
pub struct Messages;
