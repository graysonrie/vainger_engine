use std::marker::PhantomData;

use super::*;

/// Component whose value can be copied into a [`BitmapText`].
///
/// `Unpin` lets [`MirrorText`]'s `FromTemplate` derive store a `PhantomData<T>` marker.
pub trait TextSource: Component + Unpin {
    fn text(&self) -> String;
}

/// Bitmap-text entities whose [`MirrorText`] points at this entity.
#[derive(Component)]
#[relationship_target(relationship = MirrorText<T>)]
pub struct TextMirrors<T: TextSource> {
    #[relationship]
    mirrors: Vec<Entity>,
    _source: PhantomData<T>,
}

/// Keeps a [`BitmapText`] in sync with the `T` on `source`.
///
/// `source` may be this entity. One source can drive many texts; each text
/// points at a single source.
#[derive(Component, FromTemplate)]
#[relationship(relationship_target = TextMirrors<T>, allow_self_referential)]
pub struct MirrorText<T: TextSource> {
    #[relationship]
    pub source: Entity,
    _source: PhantomData<T>,
}
impl<T: TextSource> MirrorText<T> {
    pub fn source(source: Entity) -> Self {
        Self {
            source,
            _source: PhantomData::<T>,
        }
    }
}

fn sync_text<T: TextSource>(
    targets: Query<(Ref<T>, &TextMirrors<T>)>,
    mut text: Query<&mut BitmapText>,
) {
    for (source, mirrors) in &targets {
        if !source.is_changed() {
            continue;
        }
        let next = source.text();
        let mut target_texts = text.iter_many_mut(&mirrors.mirrors).matched();
        while let Some(mut tgt_text) = target_texts.fetch_next() {
            if tgt_text.text != next {
                tgt_text.text = next.clone();
            }
        }
    }
}

pub trait AppSyncTextExt {
    /// You will have to implement `TextSource` on `T` so the app knows how to format it
    fn add_text_sync<T: TextSource>(&mut self) -> &mut Self;
}
impl AppSyncTextExt for App {
    fn add_text_sync<T: TextSource>(&mut self) -> &mut Self {
        self.add_systems(Update, sync_text::<T>)
    }
}
