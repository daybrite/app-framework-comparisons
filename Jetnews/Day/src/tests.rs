use super::*;

#[test]
fn routes_keep_story_aliases_distinct_and_restore_the_same_article() {
    for post in posts() {
        assert_eq!(Post::from_key(&post.key()), Some(post));
    }
    assert_ne!(POPULAR[1].key(), RECOMMENDED[0].key());
    assert_eq!(LEAD.key(), HISTORY[0].key());
    assert!(Post::from_key("invalid").is_none());
}

#[test]
fn feed_points_to_six_complete_articles() {
    let mut articles = HashSet::new();
    for post in [LEAD]
        .into_iter()
        .chain(RECOMMENDED)
        .chain(POPULAR)
        .chain(HISTORY)
    {
        let story = post.article();
        assert!(story.url.starts_with("https://"));
        assert!(!story.title.is_empty());
        assert_eq!(story.paragraphs.len(), [19, 33, 6, 8, 36, 25][post.story]);
        for p in &story.paragraphs {
            for m in &p.marks {
                assert!(p.text.get(m.start..m.end).is_some());
            }
        }
        articles.insert(story.id.as_str());
    }
    assert_eq!(articles.len(), 6);
}

#[test]
fn bookmark_follows_the_id_not_the_image() {
    let app = News::new();
    toggle(app.saved, LEAD.id());
    assert!(app.saved.get_untracked().contains(HISTORY[0].id()));
    assert_eq!(POPULAR[1].article().title, RECOMMENDED[0].article().title);
    toggle(app.saved, POPULAR[1].id());
    assert!(!app.saved.get_untracked().contains(RECOMMENDED[0].id()));
    toggle(app.saved, HISTORY[0].id());
    assert_eq!(app.saved.get_untracked(), HashSet::from([POPULAR[1].id()]));
}
#[test]
fn back_closes_the_drawer_then_leaves_interests_then_the_story() {
    let app = News::new();
    app.opened.set(Some(LEAD));
    app.navigate(true);
    app.drawer.set(true);
    app.back();
    assert!(!app.drawer.get_untracked() && app.interests.get_untracked());
    app.back();
    assert!(!app.interests.get_untracked());
    assert_eq!(app.opened.get_untracked(), Some(LEAD));
    app.back();
    assert_eq!(app.opened.get_untracked(), None);
}
#[test]
fn kotlin_in_two_sections_and_across_tabs_is_independent() {
    let app = News::new();
    let android = Interest::Topic(0, 1);
    let programming = Interest::Topic(1, 0);
    toggle(app.selected, android);
    toggle(app.selected, programming);
    toggle(app.selected, Interest::Person(0));
    toggle(app.selected, Interest::Publication(0));
    toggle(app.selected, programming);
    assert_eq!(
        app.selected.get_untracked(),
        HashSet::from([android, Interest::Person(0), Interest::Publication(0)])
    );
}
#[test]
fn fifth_request_fails_without_losing_posts_and_retry_recovers() {
    let app = News::new();
    for attempt in 1..=11 {
        let token = app.begin();
        assert_eq!(token, attempt);
        assert!(app.refreshing.get_untracked());
        assert!(!app.failed.get_untracked());
        app.complete(token);
        assert!(app.ready.get_untracked());
        assert!(!app.refreshing.get_untracked());
        assert_eq!(app.failed.get_untracked(), attempt % 5 == 0);
    }
}
#[test]
fn older_refresh_cannot_replace_a_newer_request() {
    let app = News::new();
    let first = app.begin();
    let latest = app.begin();
    app.complete(first);
    assert!(app.refreshing.get_untracked());
    assert!(!app.ready.get_untracked());
    app.complete(latest);
    assert!(app.ready.get_untracked());
}
