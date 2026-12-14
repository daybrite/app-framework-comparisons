//! AOSP's six articles are publication data. Keep their text and inline ranges together.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize, Debug)]
pub struct Story {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub author: String,
    pub date: String,
    pub minutes: String,
    pub url: String,
    pub paragraphs: Vec<Paragraph>,
}
#[derive(Deserialize, Debug)]
pub struct Paragraph {
    pub kind: Kind,
    pub text: String,
    pub marks: Vec<Mark>,
}
#[derive(Deserialize, Debug, PartialEq)]
pub enum Kind {
    Title,
    Caption,
    Header,
    Subhead,
    Text,
    CodeBlock,
    Quote,
    Bullet,
}
#[derive(Deserialize, Debug)]
pub struct Mark {
    pub kind: Style,
    pub start: usize,
    pub end: usize,
    pub url: String,
}
#[derive(Deserialize, Debug)]
pub enum Style {
    Bold,
    Italic,
    Link,
    Code,
}

fn library() -> &'static [Story; 6] {
    static LIBRARY: OnceLock<[Story; 6]> = OnceLock::new();
    LIBRARY.get_or_init(|| {
        #[cfg(not(test))]
        let data = day::resource(res::assets::posts_json).expect("packaged article library");
        // The headless unit test binary has no platform asset manager.
        #[cfg(test)]
        let data = std::fs::read(
            std::path::Path::new("resource/assets").join(res::assets::posts_json.as_str()),
        )
        .expect("article fixture");
        serde_json::from_slice(data.as_slice()).expect("Jetnews article schema")
    })
}

pub fn posts() -> impl Iterator<Item = Post> {
    std::iter::once(LEAD)
        .chain(RECOMMENDED)
        .chain(POPULAR)
        .chain(HISTORY)
}

/// Copies in the carousel and history have their own IDs, just like PostsData.kt.
/// The lead and first history item genuinely share the same ID and bookmark.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Post {
    pub story: usize,
    alias: Option<&'static str>,
}
impl Route for Post {
    fn key(&self) -> String {
        self.id().to_owned()
    }
    fn from_key(key: &str) -> Option<Self> {
        posts().find(|p| p.id() == key)
    }
    fn title(&self) -> String {
        self.article().title.clone()
    }
}
impl Post {
    const fn new(story: usize) -> Self {
        Self { story, alias: None }
    }
    const fn copy(story: usize, alias: &'static str) -> Self {
        Self {
            story,
            alias: Some(alias),
        }
    }
    pub fn id(self) -> &'static str {
        self.alias.unwrap_or_else(|| self.article().id.as_str())
    }
    pub fn article(self) -> &'static Story {
        &library()[self.story]
    }
    pub fn art(self) -> ImageName {
        use res::images::*;
        [post_1, post_2, post_3, post_4, post_5, post_6][self.story].clone()
    }
    pub fn thumb(self) -> ImageName {
        use res::images::*;
        [
            post_1_thumb,
            post_2_thumb,
            post_3_thumb,
            post_4_thumb,
            post_5_thumb,
            post_6_thumb,
        ][self.story]
            .clone()
    }
}
pub const LEAD: Post = Post::new(5);
pub const RECOMMENDED: [Post; 3] = [Post::new(0), Post::new(1), Post::new(2)];
pub const POPULAR: [Post; 3] = [Post::new(4), Post::copy(0, "post6"), Post::copy(1, "post7")];
pub const HISTORY: [Post; 4] = [
    LEAD,
    Post::copy(2, "post8"),
    Post::copy(3, "post9"),
    Post::copy(4, "post10"),
];
