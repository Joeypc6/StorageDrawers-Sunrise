//! TemplateRecipe: eight sticks around a drawer make an upgrade template, but never from a taped drawer (one whose
//! item carries its contents in `tile`), which would destroy what it holds. The basic drawers' ore recipe (two
//! templates) stays a plain shaped recipe, as in Java.

use crate::data::Kind;
use crate::util::*;
use mod_api::*;

pub(crate) struct Template;

impl CraftingRecipeKind for Template {
    type Value = ();

    fn decode(&self, _json: &str) -> Result<(), String> {
        Ok(())
    }

    fn write(&self, _value: &()) -> Result<String, String> {
        Ok("{}".to_owned())
    }

    fn matches(&self, _context: &dyn LoopContext, _value: &(), grid: CraftingGrid) -> bool {
        if grid.width != 3 || grid.height != 3 || grid.cells.len() != 9 {
            return false;
        }
        for (i, cell) in grid.cells.iter().enumerate() {
            let Some(s) = cell else { return false };
            let id = stack_id(s);
            if i == 4 {
                let Some(kind) = Kind::of(&id) else { return false };
                // The basic drawers go through the ore recipe (two templates).
                if matches!(kind, Kind::Standard { framed: false, .. }) {
                    return false;
                }
                if custom_data(s).is_some_and(|c| c.contains_key(&java("tile"))) {
                    return false;
                }
            } else if id != "minecraft:stick" {
                return false;
            }
        }
        true
    }

    fn assemble(&self, _context: &dyn LoopContext, _value: &(), _grid: CraftingGrid) -> Option<ItemStack> {
        new_stack("storagedrawers:upgrade_template", 1)
    }
}
