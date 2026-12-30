//! No shader grows dear unseen: each one's work is counted in the module the
//! renderer gets and held against its line in `budget.txt`.

use std::path::Path;

use baylee_shader_lab::budget;
use baylee_shader_lab::compose::Library;

#[test]
fn no_shader_asks_for_more_than_its_budget() {
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let library = Library::read(&checkout).unwrap();
    let counted = budget::counted(&library).unwrap();
    assert!(counted.len() > 40, "found only {} shaders", counted.len());
    // The plane replaces the felt in the slab's one draw. Keep the two
    // comparable even if someone refreshes all the ceilings together.
    let felt = counted["baylee_client_table/shaders/felt"];
    let plane = counted["baylee_client_table/shaders/felt+plane"];
    assert!(
        plane.work <= felt.work && plane.steady <= felt.steady && plane.reads <= felt.reads,
        "plane {plane:?} exceeds ordinary felt {felt:?}"
    );
    let ceilings = budget::read(Path::new(budget::FILE)).unwrap();
    let over = budget::over(&counted, &ceilings);
    assert!(
        over.is_empty(),
        "{}\n\nIf the shader can do with less (docs/perf-client.md §\"One shader at a time\"), \
         let it. If the picture is worth it, time it against the old one \
         (`shader-lab time --tree`, feature `card`), say so in the commit, and write the new \
         ceilings with `cargo run -p baylee-shader-lab -- budget`.",
        over.join("\n")
    );
}
