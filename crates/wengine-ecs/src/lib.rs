use std::ops::{Deref, DerefMut};
use std::{
    any::{Any, TypeId},
    collections::HashMap,
};
pub use wengine_ecs_derive::Component;

// Allow proc-macros to resolve `::wengine_ecs` when used inside this crate (tests, examples)
extern crate self as wengine_ecs;

pub type Entity = u64;

pub trait Component: Any + Send + Sync + 'static {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

#[derive(Default)]
pub struct World {
    pub next_entity: Entity,
    archetypes: Vec<Archetype>,
    resources: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}

impl World {
    pub fn new() -> Self {
        Self {
            next_entity: 0,
            archetypes: Vec::new(),
            resources: HashMap::new(),
        }
    }
}

pub struct Archetype {
    components: HashMap<TypeId, Vec<Box<dyn Component>>>,
    entities: Vec<Entity>,
}

impl Archetype {
    pub fn new() -> Self {
        Self {
            components: HashMap::new(),
            entities: Vec::new(),
        }
    }
}

pub trait SystemFn<World> {
    fn run(&mut self, world: &mut World);
}

pub struct System<F, A> {
    pub(crate) func: F,
    pub(crate) _marker: std::marker::PhantomData<A>,
}

impl<F, A> SystemFn<World> for System<F, A>
where
    for<'a> F: FnMut(<A as SystemParam>::Param<'a>) + 'static,
    A: SystemParam,
{
    fn run(&mut self, world: &mut World) {
        let param = A::fetch(world);
        (self.func)(param);
    }
}

pub trait SystemParam {
    type Param<'a>;
    fn fetch<'a>(world: &'a mut World) -> Self::Param<'a>;
}

pub struct Query<'a, T> {
    pub world: &'a World,
    pub _marker: std::marker::PhantomData<T>,
}

pub struct QueryMut<'a, T> {
    pub(crate) world: &'a mut World,
    pub(crate) _marker: std::marker::PhantomData<T>,
}

impl<'a, T: Component> Query<'a, T> {
    pub fn iter(&self) -> impl Iterator<Item = (Entity, &T)> {
        self.world.archetypes.iter().flat_map(|archetype| {
            let vec = match archetype.components.get(&TypeId::of::<T>()) {
                Some(vec) => vec,
                None => return Vec::new().into_iter(),
            };
            (0..archetype.entities.len())
                .filter_map(move |i| {
                    let t_ref = vec[i].as_any().downcast_ref::<T>()?;
                    Some((archetype.entities[i], t_ref))
                })
                .collect::<Vec<_>>()
                .into_iter()
        })
    }
}

/// Variadic read-only query over an arbitrary-length type list using `variadics`.
pub struct VQuery<'a, V> {
    pub(crate) world: &'a World,
    pub(crate) _marker: std::marker::PhantomData<V>,
}

/// Build a variadic list of shared references `(&H, &T...)` for index within an `Archetype`.
pub trait BuildRefs<'a> {
    type Out;
    fn build(archetype: &'a Archetype, index: usize) -> Option<Self::Out>;
    fn present(archetype: &Archetype) -> bool;
}

impl<'a> BuildRefs<'a> for () {
    type Out = ();
    fn build(_archetype: &'a Archetype, _index: usize) -> Option<Self::Out> {
        Some(())
    }
    fn present(_archetype: &Archetype) -> bool {
        true
    }
}

impl<'a, H: Component, T> BuildRefs<'a> for (H, T)
where
    T: BuildRefs<'a>,
{
    type Out = (&'a H, <T as BuildRefs<'a>>::Out);
    fn build(archetype: &'a Archetype, index: usize) -> Option<Self::Out> {
        let vec = archetype.components.get(&TypeId::of::<H>())?;
        let href = vec[index].as_any().downcast_ref::<H>()?;
        let tail = <T as BuildRefs<'a>>::build(archetype, index)?;
        Some((href, tail))
    }
    fn present(archetype: &Archetype) -> bool {
        archetype.components.contains_key(&TypeId::of::<H>()) && T::present(archetype)
    }
}

impl<'a, V> VQuery<'a, V> {
    pub fn new(world: &'a World) -> Self {
        Self {
            world,
            _marker: std::marker::PhantomData,
        }
    }
}

impl<'a, V> VQuery<'a, V>
where
    for<'b> V: BuildRefs<'b>,
{
    pub fn iter(&self) -> impl Iterator<Item = (Entity, <V as BuildRefs<'_>>::Out)> + '_ {
        self.world.archetypes.iter().flat_map(|archetype| {
            if !<V as BuildRefs>::present(archetype) {
                return Box::new(std::iter::empty())
                    as Box<dyn Iterator<Item = (Entity, <V as BuildRefs<'_>>::Out)>>;
            }
            Box::new((0..archetype.entities.len()).filter_map(move |i| {
                let out = <V as BuildRefs>::build(archetype, i)?;
                Some((archetype.entities[i], out))
            })) as Box<dyn Iterator<Item = (Entity, <V as BuildRefs<'_>>::Out)>>
        })
    }
}

impl<'a, T: Component> QueryMut<'a, T> {
    pub fn for_each_mut<F: FnMut(Entity, &mut T)>(&mut self, mut f: F) {
        for archetype in self.world.archetypes.iter_mut() {
            if let Some(vec) = archetype.components.get_mut(&TypeId::of::<T>()) {
                for i in 0..archetype.entities.len() {
                    if let Some(t_ref) = vec[i].as_any_mut().downcast_mut::<T>() {
                        f(archetype.entities[i], t_ref);
                    }
                }
            }
        }
    }
}

macro_rules! impl_query_iter_tuple {
    ($a:ident, $b:ident) => {
        impl<'a, $a: Component, $b: Component> Query<'a, ($a, $b)> {
            pub fn iter(&self) -> Box<dyn Iterator<Item = (Entity, (&$a, &$b))> + '_> {
                Box::new(self.world.archetypes.iter().flat_map(|archetype| {
                    let $a = match archetype.components.get(&TypeId::of::<$a>()) {
                        Some(vec) => vec,
                        None => {
                            return Box::new(std::iter::empty())
                                as Box<dyn Iterator<Item = (Entity, (&$a, &$b))> + '_>
                        }
                    };
                    let $b = match archetype.components.get(&TypeId::of::<$b>()) {
                        Some(vec) => vec,
                        None => {
                            return Box::new(std::iter::empty())
                                as Box<dyn Iterator<Item = (Entity, (&$a, &$b))> + '_>
                        }
                    };
                    Box::new((0..archetype.entities.len()).filter_map(move |i| {
                        Some((
                            archetype.entities[i],
                            (
                                $a[i].as_any().downcast_ref::<$a>()?,
                                $b[i].as_any().downcast_ref::<$b>()?,
                            ),
                        ))
                    })) as Box<dyn Iterator<Item = (Entity, (&$a, &$b))> + '_>
                }))
            }
        }
    };
}
impl_query_iter_tuple!(T1, T2);

impl<T: Component> SystemParam for Query<'_, T> {
    type Param<'a> = Query<'a, T>;
    fn fetch<'a>(world: &'a mut World) -> Query<'a, T> {
        Query {
            world,
            _marker: std::marker::PhantomData,
        }
    }
}

impl<T: Component> SystemParam for QueryMut<'_, T> {
    type Param<'a> = QueryMut<'a, T>;
    fn fetch<'a>(world: &'a mut World) -> QueryMut<'a, T> {
        QueryMut {
            world,
            _marker: std::marker::PhantomData,
        }
    }
}

// Allow systems to take `&mut World` directly: `fn system(world: &mut World)`
impl SystemParam for &mut World {
    type Param<'a> = &'a mut World;
    fn fetch<'a>(world: &'a mut World) -> Self::Param<'a> {
        world
    }
}

pub struct Res<'a, T: 'static>(&'a T);
impl<'a, T: 'static> Deref for Res<'a, T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        self.0
    }
}
impl<T: Send + Sync + 'static> SystemParam for Res<'_, T> {
    type Param<'a> = Res<'a, T>;
    fn fetch<'a>(world: &'a mut World) -> Self::Param<'a> {
        let r = world
            .get_resource::<T>()
            .expect("Res<T> not found. Insert it with world.insert_resource(T)");
        Res(r)
    }
}

pub struct ResMut<'a, T: 'static>(&'a mut T);
impl<'a, T: 'static> Deref for ResMut<'a, T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        self.0
    }
}
impl<'a, T: 'static> DerefMut for ResMut<'a, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.0
    }
}
impl<T: Send + Sync + 'static> SystemParam for ResMut<'_, T> {
    type Param<'a> = ResMut<'a, T>;
    fn fetch<'a>(world: &'a mut World) -> Self::Param<'a> {
        let r = world
            .get_resource_mut::<T>()
            .expect("ResMut<T> not found. Insert it with world.insert_resource(T)");
        ResMut(r)
    }
}

// Tuple SystemParam is intentionally not implemented yet to avoid borrow conflicts.

macro_rules! impl_system_param_for_query_tuple {
    ($( $name:ident ),*) => {
        impl<'a, $( $name: Component ),*> SystemParam for Query<'a, ( $( $name ),* )> {
            type Param<'b> = Query<'b, ( $( $name ),* )>;
            fn fetch<'b>(world: &'b mut World) -> Query<'b, ( $( $name ),+ )> {
                Query { world, _marker: std::marker::PhantomData }
            }
        }
    }
}

impl_system_param_for_query_tuple!(T1, T2);
impl_system_param_for_query_tuple!(T1, T2, T3);
impl_system_param_for_query_tuple!(T1, T2, T3, T4);

#[macro_export]
macro_rules! spawn {
    ($world:expr, $($component:expr),* $(,)?) => {{
        let entity = $world.next_entity;
        $world.next_entity = $world.next_entity.wrapping_add(1);
        let components_vec: Vec<Box<dyn $crate::Component>> = vec![$(Box::new($component)),*];
        $world.get_archetype(entity, components_vec);
        entity
    }};
}

impl World {
    pub fn get_archetype(&mut self, entity: Entity, components: Vec<Box<dyn Component>>) {
        let incoming_types: Vec<TypeId> = components.iter().map(|c| c.as_any().type_id()).collect();

        let archetype = self.archetypes.iter_mut().find(|archetype| {
            let archetype_types: Vec<TypeId> = archetype.components.keys().cloned().collect();
            incoming_types.len() == archetype_types.len()
                && incoming_types.iter().all(|t| archetype_types.contains(t))
        });

        if let Some(archetype) = archetype {
            archetype.entities.push(entity);
            for component in components {
                let type_id = component.as_any().type_id();
                archetype
                    .components
                    .entry(type_id)
                    .or_default()
                    .push(component);
            }
        } else {
            let mut archetype = Archetype::new();
            archetype.entities.push(entity);
            for component in components {
                let type_id = component.as_any().type_id();
                archetype
                    .components
                    .entry(type_id)
                    .or_default()
                    .push(component);
            }
            self.archetypes.push(archetype);
        }
    }
}

impl World {
    pub fn insert_resource<T: Send + Sync + 'static>(&mut self, value: T) {
        self.resources.insert(TypeId::of::<T>(), Box::new(value));
    }
    pub fn get_resource<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.resources.get(&TypeId::of::<T>())?.downcast_ref::<T>()
    }
    pub fn get_resource_mut<T: Send + Sync + 'static>(&mut self) -> Option<&mut T> {
        self.resources
            .get_mut(&TypeId::of::<T>())?
            .downcast_mut::<T>()
    }
}

/// Trait object for running systems from a schedule.
pub trait RunnableSystem {
    fn run(&mut self, world: &mut World);
}

impl<F, A> RunnableSystem for System<F, A>
where
    for<'a> F: FnMut(<A as SystemParam>::Param<'a>) + 'static,
    A: SystemParam + 'static,
{
    fn run(&mut self, world: &mut World) {
        <Self as SystemFn<World>>::run(self, world);
    }
}

/// Simple sequential schedule of systems.
pub struct Schedule {
    systems: Vec<Box<dyn RunnableSystem>>,
}

impl Schedule {
    pub fn new() -> Self {
        Self {
            systems: Vec::new(),
        }
    }

    /// Add a system that takes `&mut World` directly: `fn system(world: &mut World)`.
    pub fn add_system(&mut self, f: impl for<'a> FnMut(&'a mut World) + 'static) {
        self.systems.push(Box::new(System::<_, &mut World> {
            func: f,
            _marker: std::marker::PhantomData,
        }));
    }

    /// Add a generic system parameterized by a `SystemParam`.
    pub fn add_system_param<F, A>(&mut self, f: F)
    where
        for<'a> F: FnMut(<A as SystemParam>::Param<'a>) + 'static,
        A: SystemParam + 'static,
    {
        self.systems.push(Box::new(System::<F, A> {
            func: f,
            _marker: std::marker::PhantomData,
        }));
    }

    pub fn run(&mut self, world: &mut World) {
        for sys in self.systems.iter_mut() {
            sys.run(world);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use variadics::var_type;
    use wengine_ecs_derive::Component;

    #[derive(Component, PartialEq, Debug, Clone, Copy)]
    struct Position(f32, f32);

    #[derive(Component)]
    struct Player;

    #[test]
    fn test_entity_creation() {
        let mut world = World::new();
        let entity = spawn!(world, Position(0.0, 0.0));
        let entity2 = spawn!(world, Position(1.0, 0.0));
        assert_eq!(entity, 0);
        assert_eq!(entity2, 1);
    }

    #[test]
    fn test_query() {
        let mut world = World::new();
        let entity = spawn!(world, Position(0.0, 0.0));
        let entity2 = spawn!(world, Position(1.0, 0.0));
        let query = Query::<Position> {
            world: &world,
            _marker: std::marker::PhantomData,
        };
        let results = query.iter().collect::<Vec<_>>();
        assert_eq!(results[0].0, entity);
        assert_eq!(results[1].0, entity2);
    }

    #[test]
    fn test_query_tuple() {
        let mut world = World::new();
        let entity = spawn!(world, Position(0.0, 0.0), Player);
        let _entity2 = spawn!(world, Position(1.0, 0.0));
        let query = Query::<(Position, Player)> {
            world: &world,
            _marker: std::marker::PhantomData,
        };
        let results = query.iter().collect::<Vec<_>>();
        assert_eq!(results[0].0, entity);
        assert_eq!(results[0].0, entity);
    }

    #[test]
    fn test_query_mut() {
        let mut world = World::new();
        let _entity = spawn!(world, Position(0.0, 0.0));
        let mut query = QueryMut::<Position> {
            world: &mut world,
            _marker: std::marker::PhantomData,
        };
        query.for_each_mut(|_, position| {
            position.0 += 1.0;
            position.1 += 2.0;
        });

        let query = Query::<Position> {
            world: &world,
            _marker: std::marker::PhantomData,
        };
        let results = query.iter().collect::<Vec<_>>();
        assert_eq!(results[0].1 .0, 1.0);
        assert_eq!(results[0].1 .1, 2.0);
    }

    #[test]
    fn test_query_mut_with_filter() {
        let mut world = World::new();
        let entity_with_player = spawn!(world, Position(0.0, 0.0), Player);
        let _entity_without_player = spawn!(world, Position(1.0, 0.0));

        let query = Query::<(Position, Player)> {
            world: &world,
            _marker: std::marker::PhantomData,
        };
        let entities_with_player: Vec<_> = query.iter().map(|(e, _)| e).collect();

        {
            let mut mut_query = QueryMut::<Position> {
                world: &mut world,
                _marker: std::marker::PhantomData,
            };
            mut_query.for_each_mut(|entity, pos| {
                if entities_with_player.contains(&entity) {
                    pos.0 += 10.0;
                    pos.1 += 20.0;
                }
            });
        }

        let query = Query::<Position> {
            world: &world,
            _marker: std::marker::PhantomData,
        };
        let results: Vec<_> = query.iter().collect();

        let (pos_with_player, pos_without_player) = if results[0].0 == entity_with_player {
            (results[0].1, results[1].1)
        } else {
            (results[1].1, results[0].1)
        };

        assert_eq!(*pos_with_player, Position(10.0, 20.0));
        assert_eq!(*pos_without_player, Position(1.0, 0.0));
    }

    #[test]
    fn test_variadic_query_three_components() {
        #[derive(Component)]
        struct Velocity(f32, f32);
        let mut world = World::new();
        let e1 = spawn!(world, Position(0.0, 0.0), Player, Velocity(0.0, 0.0));
        let _e2 = spawn!(world, Position(1.0, 1.0));

        type TL = var_type!(Position, Player, Velocity);
        let q = VQuery::<TL>::new(&world);
        let results: Vec<_> = q.iter().collect();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].0, e1);
        let pos: &Position = (results[0].1).0;
        let _player: &Player = ((results[0].1).1).0;
        let vel: &Velocity = (((results[0].1).1).1).0;
        assert_eq!(pos.0, 0.0);
        assert_eq!(pos.1, 0.0);
        assert_eq!(vel.0, 0.0);
        assert_eq!(vel.1, 0.0);
    }

    #[test]
    fn test_scheduler_mut_system() {
        let mut world = World::new();
        let _e = spawn!(world, Position(0.0, 0.0));

        let mut schedule = Schedule::new();
        schedule.add_system_param::<_, QueryMut<Position>>(|mut q| {
            q.for_each_mut(|_, p| {
                p.0 += 5.0;
                p.1 += 10.0;
            });
        });

        schedule.run(&mut world);

        let q = Query::<Position> {
            world: &world,
            _marker: std::marker::PhantomData,
        };
        let vals: Vec<_> = q.iter().collect();
        assert_eq!(vals[0].1 .0, 5.0);
        assert_eq!(vals[0].1 .1, 10.0);
    }
}
