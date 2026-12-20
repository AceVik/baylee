// WGSL for browsers that lack a language feature Bevy's shaders use.
//
// `let texture = some_binding;` names a texture or a sampler, which is the
// feature `texture_and_sampler_let`. Safari 26 does not have it, and refuses
// the material every table is made of (bevy_pbr 0.20, `pbr_fragment.wesl`): the
// table then never opens. The name goes and the binding itself stands in its
// place, to the end of the block the name was good for.
export function withoutHandleLets(code) {
  const handles = new Set();
  for (const [, name] of code.matchAll(/\bvar\s+(\w+)\s*:\s*(?:texture_|sampler)/g)) {
    handles.add(name);
  }
  const named = /\blet\s+(\w+)\s*(?::[^=;]+)?=\s*(\w+)\s*;/g;
  for (let found; (found = named.exec(code));) {
    const [line, name, handle] = found;
    if (!handles.has(handle)) continue;
    const from = found.index + line.length;
    let to = from;
    for (let depth = 0; to < code.length; to++) {
      if (code[to] === "{") depth += 1;
      else if (code[to] === "}" && --depth < 0) break;
    }
    const block = code.slice(from, to)
      .replace(new RegExp(`(?<![.\\w])${name}\\b`, "g"), handle);
    code = code.slice(0, found.index) + block + code.slice(to);
    named.lastIndex = found.index;
  }
  return code;
}

// Has every shader module of this page go through it, where that is needed.
export function speakPlainWgsl() {
  const known = navigator.gpu?.wgslLanguageFeatures;
  if (!known || known.has("texture_and_sampler_let")) return;
  const create = GPUDevice.prototype.createShaderModule;
  GPUDevice.prototype.createShaderModule = function (asked) {
    return create.call(this, { ...asked, code: withoutHandleLets(asked.code) });
  };
}
