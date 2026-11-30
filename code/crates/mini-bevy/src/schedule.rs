//! Schedules: ordered lists of systems, grouped into batches that could run
//! in parallel.

use crate::system::{BoxedSystem, IntoSystem};
use crate::world::World;

/// A condition: a system that returns `bool`.
pub type BoxedCondition = BoxedSystem<(), bool>;

// ANCHOR: configs
/// Systems ready to be added to a schedule, with their run conditions.
#[derive(Default)]
pub struct ScheduleConfigs {
    /// Each system and the indices (into `conditions`) of the conditions that
    /// must all hold for it to run.
    systems: Vec<(BoxedSystem, Vec<usize>)>,
    conditions: Vec<BoxedCondition>,
}

impl ScheduleConfigs {
    /// Move the systems and conditions of `other` to the end of `self`,
    /// shifting its condition indices past the conditions already here.
    fn append(&mut self, other: ScheduleConfigs) {
        let offset = self.conditions.len();
        self.conditions.extend(other.conditions);
        self.systems
            .extend(other.systems.into_iter().map(|(system, conditions)| {
                (system, conditions.into_iter().map(|c| c + offset).collect())
            }));
    }
}

/// What `add_systems` accepts: a system, a tuple of things it accepts, or the
/// result of `run_if`.
pub trait IntoScheduleConfigs<Marker>: Sized {
    fn into_configs(self) -> ScheduleConfigs;

    /// Run these systems only when `condition` returns `true`.
    fn run_if<M>(self, condition: impl IntoSystem<(), bool, M>) -> ScheduleConfigs {
        let mut configs = self.into_configs();
        let index = configs.conditions.len();
        configs
            .conditions
            .push(Box::new(IntoSystem::into_system(condition)));
        for (_, conditions) in &mut configs.systems {
            conditions.push(index);
        }
        configs
    }
}

/// Already converted.
impl IntoScheduleConfigs<()> for ScheduleConfigs {
    fn into_configs(self) -> ScheduleConfigs {
        self
    }
}

/// One system. Its marker is the marker of its `IntoSystem` impl.
impl<F, Marker> IntoScheduleConfigs<Marker> for F
where
    F: IntoSystem<(), (), Marker>,
{
    fn into_configs(self) -> ScheduleConfigs {
        let system: BoxedSystem = Box::new(IntoSystem::into_system(self));
        ScheduleConfigs {
            systems: vec![(system, Vec::new())],
            ..ScheduleConfigs::default()
        }
    }
}

/// Tag for tuples.
#[derive(Debug, Clone, Copy)]
pub struct ScheduleConfigTupleMarker;

/// A tuple: its marker is the tuple of the markers of its elements, so tuples
/// can nest: `(a, (b, c).run_if(cond), d)`.
macro_rules! impl_system_collection {
    ($(($P:ident, $S:ident)),*) => {
        #[allow(non_snake_case)]
        impl<$($P, $S: IntoScheduleConfigs<$P>),*>
            IntoScheduleConfigs<(ScheduleConfigTupleMarker, $($P,)*)> for ($($S,)*)
        {
            fn into_configs(self) -> ScheduleConfigs {
                let ($($S,)*) = self;
                let mut all = ScheduleConfigs::default();
                $( all.append($S.into_configs()); )*
                all
            }
        }
    };
}
overload_macros::all_tuples!(impl_system_collection, 1, 12, P, S);
// ANCHOR_END: configs

// ANCHOR: schedule
#[derive(Default)]
pub struct Schedule {
    configs: ScheduleConfigs,
    /// How many systems and conditions `initialize` has seen.
    initialized: (usize, usize),
}

impl Schedule {
    pub fn new() -> Schedule {
        Schedule::default()
    }

    pub fn add_systems<M>(
        &mut self,
        systems: impl IntoScheduleConfigs<M>,
    ) -> &mut Self {
        self.configs.append(systems.into_configs());
        self
    }

    /// Initialize the systems added since the last call: create their state
    /// and check their accesses. Conflicts inside one system panic here,
    /// before anything runs.
    pub fn initialize(&mut self, world: &mut World) {
        let ScheduleConfigs {
            systems,
            conditions,
        } = &mut self.configs;
        let (seen_systems, seen_conditions) = self.initialized;
        for condition in &mut conditions[seen_conditions..] {
            condition.initialize(world);
        }
        for (system, _) in &mut systems[seen_systems..] {
            system.initialize(world);
        }
        self.initialized = (systems.len(), conditions.len());
    }

    /// Run every system once, in order. Each condition is evaluated at most once.
    pub fn run(&mut self, world: &mut World) {
        self.initialize(world);
        let ScheduleConfigs {
            systems,
            conditions,
        } = &mut self.configs;
        let mut results: Vec<Option<bool>> = vec![None; conditions.len()];
        for (system, indices) in systems {
            // `&`, not `&&`: every condition of the system is evaluated, even
            // after one is false, as in Bevy.
            let run = indices.iter().fold(true, |run, &c| {
                run & *results[c].get_or_insert_with(|| conditions[c].run((), world))
            });
            if run {
                system.run((), world);
            }
        }
    }

    /// The names of the systems, in order.
    pub fn system_names(&self) -> Vec<String> {
        self.configs
            .systems
            .iter()
            .map(|(s, _)| s.name().to_string())
            .collect()
    }

    /// Split the systems, in order, into batches of pairwise compatible
    /// systems. The systems of a batch could run in parallel; batches run one
    /// after the other. Call `initialize` first.
    pub fn batches(&self) -> Vec<Vec<String>> {
        let mut batches: Vec<Vec<&BoxedSystem>> = Vec::new();
        for (system, _) in &self.configs.systems {
            let fits = |batch: &[&BoxedSystem]| {
                batch
                    .iter()
                    .all(|s| s.access().is_compatible(system.access()))
            };
            match batches.last_mut() {
                Some(batch) if fits(batch) => batch.push(system),
                _ => batches.push(vec![system]),
            }
        }
        batches
            .into_iter()
            .map(|batch| batch.iter().map(|s| s.name().to_string()).collect())
            .collect()
    }

    /// Every pair of systems that may not run at the same time, with the data
    /// they conflict on. Call `initialize` first.
    pub fn conflicts(&self) -> Vec<(String, String, Vec<String>)> {
        let mut out = Vec::new();
        let mut rest = self.configs.systems.as_slice();
        while let [(a, _), later @ ..] = rest {
            for (b, _) in later {
                let data = a.access().conflicts_with(b.access());
                if !data.is_empty() {
                    out.push((a.name().to_string(), b.name().to_string(), data));
                }
            }
            rest = later;
        }
        out
    }
}
// ANCHOR_END: schedule

// ANCHOR: app
/// A world and one schedule: enough to make the examples look like Bevy.
#[derive(Default)]
pub struct App {
    pub world: World,
    pub schedule: Schedule,
}

impl App {
    pub fn new() -> App {
        App::default()
    }

    pub fn insert_resource<T: 'static>(&mut self, value: T) -> &mut Self {
        self.world.insert_resource(value);
        self
    }

    pub fn add_systems<M>(
        &mut self,
        systems: impl IntoScheduleConfigs<M>,
    ) -> &mut Self {
        self.schedule.add_systems(systems);
        self
    }

    /// Run the schedule once.
    pub fn update(&mut self) -> &mut Self {
        self.schedule.run(&mut self.world);
        self
    }
}
// ANCHOR_END: app
