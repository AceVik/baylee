//! What the shader checks share with the screens crate's: validating a shader
//! the way `wgpu` will, and reading a `const` out of a `.wesl` file.

/// Compose an embedded WESL entry point through Bevy's import resolver,
/// then validate the resulting WGSL even on machines without a GPU.
///
/// # Panics
/// If a module cannot be resolved, parsed or validated.
pub fn check_wesl(libraries: &[(&str, &'static str)], entry: &str, source: &'static str) {
    use bevy::prelude::*;
    use bevy::shader::{ShaderCache, ShaderCacheSource};

    let mut assets = Assets::<Shader>::default();
    let mut cache = ShaderCache::new((), |(), source, _| {
        let ShaderCacheSource::Wgsl(wgsl) = source else {
            panic!("expected composed WGSL")
        };
        check_wgsl(&wgsl, "");
        Ok(())
    });
    let mut install = |path: &str, body: &'static str| {
        let shader = Shader::from_wesl(body, format!("embedded://{path}"));
        let id = assets.add(shader.clone()).id();
        cache.set_shader(id, shader);
        id
    };
    for (path, body) in libraries {
        install(path, body);
    }
    let id = install(entry, source);
    cache.get(0, id, &[]).expect("compose WESL");
}

/// Parses and validates a shader the way `wgpu` will.
///
/// The shaders are WESL (bevy 0.20 composes them with the `wesl` crate),
/// and what they add to WGSL here is two things naga cannot see, both
/// stripped first: `import …;` lines, which bevy resolves against its own
/// modules and ours, and `constants::MATERIAL_BIND_GROUP`, which the
/// pipeline substitutes. What the imports bring in is stubbed by the
/// caller with the same shapes bevy declares, so a use that would not
/// type-check against the real ones does not type-check here either.
///
/// # Panics
///
/// Panics if `source` does not parse as WGSL or does not validate.
pub fn check_wgsl(source: &str, prelude: &str) {
    // An import statement runs to its `;`, which may be lines later.
    let mut in_import = false;
    let body: String = source
        .lines()
        .filter(|line| {
            in_import |= line.trim_start().starts_with("import ");
            let keep = !in_import;
            in_import &= !line.contains(';');
            keep
        })
        .collect::<Vec<_>>()
        .join("\n")
        .replace("constants::MATERIAL_BIND_GROUP", "3");
    let full = format!("{prelude}{body}");

    let module = naga::front::wgsl::parse_str(&full)
        .unwrap_or_else(|e| panic!("does not parse:\n{}", e.emit_to_string(&full)));
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .unwrap_or_else(|e| panic!("does not validate: {e:?}"));
}

/// The value of a `const` declared in a WGSL file.
///
/// Reading the shader's own text is the only way these constants can be
/// checked at all: one side is a Rust `const` the compiler knows about,
/// the other is a number in a `.wesl` file that nothing but the GPU ever
/// parses. A mismatch is silent, and looks like a rail drawn in the wrong
/// place on a machine nobody is testing on.
///
/// # Panics
///
/// Panics if the shader declares no `const` of that name or its value cannot be read as a number.
pub fn wgsl_const(source: &str, name: &str) -> f32 {
    let head = format!("const {name}:");
    let line = source
        .lines()
        .map(str::trim_start)
        .find(|line| line.starts_with(&head))
        .unwrap_or_else(|| panic!("no `{name}` in the shader"));
    let value = line
        .rsplit_once('=')
        .and_then(|(_, rhs)| rhs.trim().strip_suffix(';'))
        .unwrap_or_else(|| panic!("cannot read `{line}`"));
    // A ratio stays written as one — `63.0 / 88.0` says what it is and
    // `0.7159091` does not — so the one operator that appears in these
    // constants is evaluated here rather than banned from the shader.
    let number = |text: &str| -> f32 {
        let text = text.trim().trim_end_matches('u');
        // A mask is written as a mask — `0x7ff` says eleven bits and
        // `2047` says nothing — so the one other literal form these
        // constants use is read here too.
        if let Some(digits) = text.strip_prefix("0x") {
            return u32::from_str_radix(digits, 16)
                .unwrap_or_else(|_| panic!("`{text}` is not a number")) as f32;
        }
        text.parse()
            .unwrap_or_else(|_| panic!("`{text}` is not a number"))
    };
    match value.split_once('/') {
        Some((num, den)) => number(num) / number(den),
        None => number(value),
    }
}
