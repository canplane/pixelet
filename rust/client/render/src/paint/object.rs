// pxl-render/paint/object.rs

//! What the object store's values are drawn as, as the catalog defines them.

use pxl_spec::asset::Look;
use pxl_spec::asset::cube::{ALL_CUBES, Sentinel, cube_look};
use pxl_spec::asset::decor::DECORS;

use std::sync::LazyLock;

/// The one painter, built once from the catalog.
pub static PAINTER: LazyLock<Painter> = LazyLock::new(Painter::new);

/// A look for every state the catalog names. A cube has its own look. Air and decor have
/// none, as no cell is drawn as them.
pub struct Painter {
    looks: Vec<Option<Look>>,
}

impl Default for Painter {
    fn default() -> Self {
        Painter::new()
    }
}

impl Painter {
    pub fn new() -> Painter {
        // A state past a leaf's width is a catalog bug and is not named.
        let named = ALL_CUBES
            .iter()
            .copied()
            .chain([Sentinel::Air as u32])
            .chain(DECORS.iter().map(|d| d.id));
        let state_cnt = named
            .filter(|&s| s < u16::MAX as u32)
            .max()
            .map_or(0, |s| s as usize + 1);
        let mut looks = vec![None; state_cnt];
        for &cube in ALL_CUBES.iter() {
            if let Some(l) = looks.get_mut(cube as usize) {
                *l = cube_look(cube);
            }
        }
        Painter { looks }
    }

    /// The number of states. Every state the catalog names is below it.
    pub fn state_cnt(&self) -> usize {
        self.looks.len()
    }

    /// The look of `state`; none for air, decor and a state the catalog does not name.
    pub fn look_of(&self, state: u32) -> Option<Look> {
        self.looks.get(state as usize).copied().flatten()
    }
}
