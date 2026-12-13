use std::{marker::PhantomData, time::Duration};

use crate::prelude::*;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct EventTimerTickSet;

pub trait AppEventTimerExt {
    fn add_event_timer<E: Event<Trigger<'static>: Default> + Default>(&mut self) -> &mut Self;
    fn add_entity_event_timer<E: EntityEvent<Trigger<'static>: Default> + Default>(
        &mut self,
    ) -> &mut Self;
}

impl AppEventTimerExt for App {
    fn add_event_timer<E: Event<Trigger<'static>: Default> + Default>(&mut self) -> &mut Self {
        register_timer::<E>(self)
    }
    fn add_entity_event_timer<E: EntityEvent<Trigger<'static>: Default> + Default>(
        &mut self,
    ) -> &mut Self {
        register_entity_timer::<E>(self)
    }
}

pub(crate) fn register_timer<E: Event<Trigger<'static>: Default> + Default>(
    app: &mut App,
) -> &mut App {
    app.add_systems(Update, tick::<E>.in_set(EventTimerTickSet));

    app
}

pub(crate) fn register_entity_timer<E: EntityEvent<Trigger<'static>: Default> + Default>(
    app: &mut App,
) -> &mut App {
    app.add_systems(Update, tick_entity_event::<E>.in_set(EventTimerTickSet));

    app
}

/// Triggers the event after ending. Removes the EventTimer component too.
///
/// **IMPORTANT**: you will need to register the event timer on the `App` with
/// `App.add_event_timer`, otherwise, the timer will not count down
#[derive(Component)]
pub struct EventTimer<E: Event<Trigger<'static>: Default> + Default> {
    timer: Timer,
    _p: PhantomData<E>,
}

impl<E: Event<Trigger<'static>: Default> + Default> EventTimer<E> {
    pub fn new(duration: Duration) -> Self {
        Self {
            timer: Timer::new(duration, TimerMode::Once),
            _p: PhantomData::<E>,
        }
    }
    pub fn from_secs(secs: f32) -> Self {
        Self::new(Duration::from_secs_f32(secs))
    }
}

fn tick<E: Event<Trigger<'static>: Default> + Default>(
    mut commands: Commands,
    mut timers: Query<(Entity, &mut EventTimer<E>)>,
    time: Res<Time>,
) {
    for (entity, mut event_timer) in &mut timers {
        event_timer.timer.tick(time.delta());
        if event_timer.timer.just_finished() {
            commands.trigger(E::default());
            commands.entity(entity).remove::<EventTimer<E>>();
        }
    }
}

#[derive(Component)]
pub struct EntityEventTimer<E: EntityEvent> {
    timer: Timer,
    make_event: fn(Entity) -> E,
}

impl<E: EntityEvent<Trigger<'static>: Default>> EntityEventTimer<E> {
    pub fn new(duration: Duration, make_event: fn(Entity) -> E) -> Self {
        Self {
            timer: Timer::new(duration, TimerMode::Once),
            make_event,
        }
    }

    pub fn from_secs(secs: f32, make_event: fn(Entity) -> E) -> Self {
        Self::new(Duration::from_secs_f32(secs), make_event)
    }
}

fn tick_entity_event<E: EntityEvent<Trigger<'static>: Default>>(
    mut commands: Commands,
    mut timers: Query<(Entity, &mut EntityEventTimer<E>)>,
    time: Res<Time>,
) {
    for (entity, mut event_timer) in &mut timers {
        event_timer.timer.tick(time.delta());
        if event_timer.timer.just_finished() {
            let make_event = event_timer.make_event;
            commands.entity(entity).trigger(make_event);
            commands.entity(entity).remove::<EntityEventTimer<E>>();
        }
    }
}
