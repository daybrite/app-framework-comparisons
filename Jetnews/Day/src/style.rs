//! Jetnews Material roles and the original Montserrat faces.
use super::*;
use day::Ink;
#[cfg(all(target_os = "android", feature = "material"))]
mod android {
    use day_platform_android::{downcast, java, java_class};
    java_class! {
        Resources => android.content.res.Resources,
        methods {
            static fn getSystem() -> android.content.res.Resources,
            fn getIdentifier(name: JString, kind: JString, package: JString) -> jint,
            fn getColor(id: jint) -> jint
        },
    }
    java_class! {
        pub Heading => android.widget.TextView,
        methods { fn setBreakStrategy(strategy: jint) },
    }
    // Android 14 exposes Material’s wallpaper-derived semantic colors as system resources.
    pub fn resolve(name: &str, fallback: u32) -> u32 {
        java(|env| {
            let system = Resources::getSystem(env)?;
            let resources = downcast::<Resources>(env, &system)?;
            let role = env.new_string(name)?;
            let kind = env.new_string("color")?;
            let package = env.new_string("android")?;
            let id = resources.getIdentifier(env, &role, &kind, &package)?;
            if id == 0 {
                Ok(fallback)
            } else {
                Ok(resources.getColor(env, id)? as u32 & 0xffffff)
            }
        })
        .unwrap_or(fallback)
    }
}
fn role(name: &str, light: u32, dark: u32) -> Ink {
    #[cfg(all(target_os = "android", feature = "material"))]
    let (light, dark) = (
        android::resolve(&format!("system_{name}_light"), light),
        android::resolve(&format!("system_{name}_dark"), dark),
    );
    let _ = name;
    Ink::adaptive(Color::hex(light), Color::hex(dark))
}
macro_rules! roles {
    ($($func:ident:$name:literal,$light:literal,$dark:literal;)+) => {$(
        pub fn $func()->Ink{
            thread_local!{static INK:Ink=role($name,$light,$dark);}
            INK.with(|value|*value)
        }
    )+};
}
roles! {
    surface_color:"surface",0xfffbff,0x201a1a;
    ink:"on_surface",0x201a1a,0xece0df;
    muted:"on_surface_variant",0x524343,0xd7c1c1;
    primary:"primary",0xbf0031,0xffb3b4;
    on_primary:"on_primary",0xffffff,0x680016;
    selected:"secondary_container",0xffdadb,0x5d3f40;
    selected_ink:"on_secondary_container",0x2c1516,0xffdadb;
    container:"surface_container",0xf9ebea,0x292222;
    panel:"surface_container_low",0xfff1f1,0x251e1e;
    card:"surface_container_highest",0xf4dddd,0x524343;
}
#[derive(Clone, Copy)]
pub enum Type {
    Headline,
    Header,
    Subhead,
    Title,
    Section,
    Label,
    Small,
    Body,
    Caption,
    Meta,
    Paragraph,
    Code,
}
use Type::*;
pub fn font(role: Type) -> Font {
    match role {
        Section => Font::custom(res::fonts::jetnews_medium, 16.),
        Label => Font::custom(res::fonts::jetnews_medium, 14.),
        Small => Font::custom(res::fonts::jetnews_medium, 12.),
        Code => Font::System(16.),
        _ => Font::custom(res::fonts::montserrat, metrics(role).0),
    }
}
fn metrics(role: Type) -> (f64, f64, f64) {
    match role {
        Headline => (32., 40., 0.),
        Header => (28., 36., 0.),
        Subhead => (24., 32., 0.),
        Title => (22., 28., 0.),
        Section => (16., 24., 0.15),
        Label => (14., 20., 0.1),
        Small => (12., 16., 0.5),
        Body => (16., 24., 0.5),
        Caption => (14., 20., 0.25),
        Meta => (12., 16., 0.4),
        Paragraph => (16., 28., 0.5),
        Code => (16., 24., 0.),
    }
}
pub fn txt<M>(s: impl IntoText<M>, role: Type) -> impl Piece + LabelBuilder {
    let (size, height, tracking) = metrics(role);
    label(s)
        .font(font(role))
        .line_height(height / size)
        .letter_spacing(tracking / size)
        .color(ink())
}
// Compose specifies LineBreak.Heading. Ask TextView to balance the same headlines.
pub fn heading(text: &'static str, role: Type) -> impl Piece {
    let view = txt(text, role).max_lines(match role {
        Type::Section => 3,
        Type::Subhead => 2,
        _ => 0,
    });
    #[cfg(all(target_os = "android", feature = "material"))]
    let view = view.tweak(day_toolkit_material::android(|view, _, env| {
        day_toolkit_material::java_in(env, |env| {
            let label = day_toolkit_material::downcast::<android::Heading>(env, view)?;
            label.setBreakStrategy(env, 2)
        });
    }));
    view
}
pub fn glyph(name: VectorName, tint: Ink, size: f64) -> impl Piece {
    vector(name).tint(tint).decorative().frame(size, size)
}
pub fn icon(
    name: VectorName,
    tint: Ink,
    text: LocalizedText,
    f: impl Fn() + 'static,
) -> impl Piece {
    button(text)
        .image(name)
        .icon_only()
        .plain()
        .icon_tint(tint)
        .action(f)
}
pub(super) fn bookmark(app: News, post: Post) -> impl Piece {
    let id = post.id();
    let saved = move || app.saved.with(|s| s.contains(id));
    button(move || {
        if saved() {
            str::unbookmark().format()
        } else {
            str::bookmark().format()
        }
    })
    .image(move || {
        if saved() {
            v::bookmark
        } else {
            v::bookmark_outline
        }
    })
    .icon_only()
    .plain()
    .icon_tint(move || if saved() { primary() } else { ink() })
    .selected(saved)
    .action(move || toggle(app.saved, id))
}
// A snackbar uses the opposite appearance to stand out over the feed.
pub fn inverse(value: Ink) -> Ink {
    match value {
        Ink::Adaptive { light, dark } => Ink::adaptive(dark, light),
        other => other,
    }
}
pub fn rule() -> impl Piece {
    rectangle()
        .fill(ink())
        .height(1.)
        .opacity(0.08)
        .grow(Dimension::Width)
}
