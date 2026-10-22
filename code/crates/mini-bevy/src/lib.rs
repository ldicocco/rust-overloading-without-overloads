//! A miniature of Bevy's ECS.
//!
//! The traits and markers mirror `bevy_ecs` 0.20: `SystemParam` with a
//! generic associated type `Item<'w, 's>` and the `init_state` /
//! `init_access` / `get_param` protocol; `SystemParamFunction<Marker>` with the
//! function-pointer marker and the double higher-ranked `FnMut` bound;
//! `HasSystemInput` and `In<T>`; `IntoSystem<In, Out, Marker>` with the tags
//! `IsFunctionSystem` and `IsExclusiveFunctionSystem` (the second as in Bevy
//! 0.14–0.19: 0.20 made `&mut World` a system parameter); `IntoScheduleConfigs`
//! for tuples with `ScheduleConfigTupleMarker`; `QueryData` for references and
//! tuples; `Bundle` for components and tuples. What is missing is everything
//! that is not about types: storage is a map of `RefCell`s, nothing runs in
//! parallel (the schedule only computes which systems could), there is no
//! change detection, no commands, no events and no `unsafe` code.
//!
//! ```
//! use mini_bevy::{App, Component, Query, Res, ResMut};
//!
//! struct Position(f32);
//! struct Velocity(f32);
//! impl Component for Position {}
//! impl Component for Velocity {}
//!
//! struct Time(f32);
//! #[derive(Default)]
//! struct Moved(u32);
//!
//! fn movement(mut q: Query<(&mut Position, &Velocity)>, time: Res<Time>) {
//!     for (p, v) in &mut q {
//!         p.0 += v.0 * time.0;
//!     }
//! }
//!
//! fn count(mut q: Query<&Position>, mut moved: ResMut<Moved>) {
//!     moved.0 += q.iter_mut().count() as u32;
//! }
//!
//! let mut app = App::new();
//! app.insert_resource(Time(0.5)).insert_resource(Moved::default());
//! app.world.spawn((Position(0.0), Velocity(2.0)));
//! app.world.spawn(Position(10.0));
//! app.add_systems((movement, count));
//! app.update().update();
//!
//! assert_eq!(app.world.resource::<Moved>().0, 4);
//! let first = app.world.entities().next().unwrap();
//! assert_eq!(app.world.get::<Position>(first).unwrap().0, 2.0);
//! ```

pub mod access;
pub mod param;
pub mod query;
pub mod schedule;
pub mod system;
pub mod world;

pub use access::{Access, short_type_name};
pub use param::{Local, Res, ResMut, SystemParam, SystemParamItem};
pub use query::{Query, QueryData};
pub use schedule::{
    App, BoxedCondition, IntoScheduleConfigs, Schedule, ScheduleConfigTupleMarker,
    ScheduleConfigs,
};
pub use system::{
    BoxedSystem, ExclusiveFunctionSystem, ExclusiveSystemParamFunction, FunctionSystem,
    HasSystemInput, In, IntoSystem, IsExclusiveFunctionSystem, IsFunctionSystem,
    PipeSystem, System, SystemParamFunction,
};
pub use world::{Bundle, Component, Entity, World};

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    struct Score(u32);
    struct Time(f32);
    #[derive(Default)]
    struct Log(Vec<String>);
    struct Paused(bool);

    #[derive(Debug, PartialEq)]
    struct Pos(i32);
    struct Vel(i32);
    struct Name(&'static str);
    impl Component for Pos {}
    impl Component for Vel {}
    impl Component for Name {}

    fn tick(mut t: ResMut<Time>) {
        t.0 += 0.5;
    }
    fn award(mut s: ResMut<Score>, t: Res<Time>) {
        s.0 += (t.0 * 10.0) as u32;
    }
    fn report(s: Res<Score>, t: Res<Time>, mut log: ResMut<Log>) {
        log.0.push(format!("t={:.1} score={}", t.0, s.0));
    }
    fn count_calls(mut n: Local<u32>, mut log: ResMut<Log>) {
        *n += 1;
        log.0.push(format!("count_calls {}", *n));
    }
    fn nothing() {}
    fn read_score(_: Res<Score>) {}
    fn movement(mut q: Query<(&mut Pos, &Vel)>) {
        for (p, v) in &mut q {
            p.0 += v.0;
        }
    }
    fn names(mut q: Query<(Entity, &Name, Option<&Pos>)>, mut log: ResMut<Log>) {
        for (e, name, pos) in q.iter_mut() {
            log.0
                .push(format!("{} {} {:?}", e.0, name.0, pos.map(|p| p.0)));
        }
    }
    fn not_paused(p: Res<Paused>) -> bool {
        !p.0
    }
    fn setup(world: &mut World) {
        world.insert_resource(Log::default());
    }
    fn seven() -> u32 {
        7
    }
    fn double(In(x): In<u32>) -> u32 {
        x * 2
    }
    fn store(In(x): In<u32>, mut s: ResMut<Score>) {
        s.0 = x;
    }
    fn conflict(_: Res<Score>, _: ResMut<Score>) {}
    fn query_conflict(_: Query<(&Pos, &mut Pos)>) {}

    fn world() -> World {
        let mut world = World::new();
        world.insert_resource(Score(0));
        world.insert_resource(Time(0.0));
        world.insert_resource(Paused(false));
        world.run_system_once(setup);
        world
    }

    #[test]
    fn schedule_runs_and_batches() {
        let mut world = world();
        let mut schedule = Schedule::new();
        schedule.add_systems((tick, award, report, count_calls, nothing, read_score));
        schedule.initialize(&mut world);
        let batches = schedule.batches();
        assert_eq!(batches.len(), 4);
        assert_eq!(batches[3], ["count_calls", "nothing", "read_score"]);
        for _ in 0..3 {
            schedule.run(&mut world);
        }
        assert_eq!(world.resource::<Score>().0, 5 + 10 + 15);
        assert_eq!(world.resource::<Log>().0.last().unwrap(), "count_calls 3");
        assert!(
            schedule
                .conflicts()
                .iter()
                .any(|(a, b, _)| a == "tick" && b == "award")
        );
    }

    #[test]
    fn queries_bundles_conditions_and_pipes() {
        let mut world = world();
        world.spawn((Pos(0), Vel(2), Name("a")));
        world.spawn((Name("b"), (Pos(10),)));
        world.spawn(Vel(5));
        let mut schedule = Schedule::new();
        schedule.add_systems((
            (movement, names).run_if(not_paused),
            seven.pipe(double).pipe(store),
        ));
        schedule.run(&mut world);
        world.resource_mut::<Paused>().0 = true;
        schedule.run(&mut world);
        assert_eq!(world.get::<Pos>(Entity(0)).unwrap().0, 2);
        assert_eq!(world.resource::<Log>().0, ["0 a Some(2)", "1 b Some(10)"]);
        assert_eq!(world.resource::<Score>().0, 14);
        assert_eq!(world.run_system_once(seven.pipe(double)), 14);
    }

    #[test]
    fn exclusive_systems_conflict_with_everything() {
        let mut world = world();
        let mut schedule = Schedule::new();
        schedule.add_systems((nothing, setup, nothing));
        schedule.initialize(&mut world);
        assert_eq!(schedule.batches().len(), 3);
    }

    #[test]
    #[should_panic(
        expected = "system `conflict`: ResMut<Score> conflicts with Res<Score>"
    )]
    fn conflicting_access_in_one_system_panics() {
        let mut world = world();
        world.run_system_once(conflict);
    }

    #[test]
    #[should_panic(expected = "&mut Pos conflicts with &Pos")]
    fn conflicting_query_panics() {
        let mut world = world();
        world.run_system_once(query_conflict);
    }
}
