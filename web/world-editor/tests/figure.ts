// An asymmetric triangle with signed normals, colour and a highlight.
// Pad to the index width boundary to exercise both GPU index types.
export function triangle(count = 3) {
  const end = 12 + count * 24;
  const width = count <= 65535 ? 2 : 4;
  const data = new ArrayBuffer(end + 3 * width);
  const view = new DataView(data);
  view.setUint32(0, 0x42464d31);
  view.setUint32(4, count, true);
  view.setUint32(8, 3, true);
  const points = [
    [-0.7, 0, 0, 0.1, 0.7, 0.5],
    [0.54, 0, 0, 1.2, 0.2, 0.9],
    [-0.23, 1.9, 0, 0.9, 0.4, 0.1],
  ];
  [0, 1, count - 1].forEach((index, i) => {
    const offset = 12 + index * 24;
    for (let k = 0; k < 3; k++) {
      view.setFloat32(offset + k * 4, points[i][k], true);
      view.setInt16(offset + 12 + k * 2, [-19660, 0, 26214][k], true);
      view.setUint16(offset + 18 + k * 2, Math.round(points[i][k + 3] * 65535 / 4), true);
    }
    if (width === 2) view.setUint16(end + i * width, index, true);
    else view.setUint32(end + i * width, index, true);
  });
  return data;
}

// Two bones, two frames. Only the upper vertex translates in the second
// frame. Odd index count exercises the BFM2 trailer alignment.
export function movingTriangle() {
  const mesh = triangle(), start = Math.ceil(mesh.byteLength / 4) * 4;
  const bytes = new ArrayBuffer(start + 16 + 4 * 64);
  new Uint8Array(bytes).set(new Uint8Array(mesh));
  const view = new DataView(bytes);
  view.setUint32(0, 0x42464d32);
  view.setUint16(start, 2, true);
  view.setUint16(start + 2, 2, true);
  view.setUint32(start + 4, 800, true);
  view.setUint32(start + 8, 2, true);
  view.setUint32(start + 12, 3, true);
  for (let i = 0; i < 4; i++) {
    const matrix = start + 16 + i * 64;
    for (const axis of [0, 5, 10, 15]) view.setFloat32(matrix + axis * 4, 1, true);
    if (i === 3) view.setFloat32(matrix + 12 * 4, 0.5, true);
  }
  return bytes;
}

// Keep the bind geometry and the idle clip identical to the BFM2 fixture.
// Only the BFM3 UV span changes. A zero count represents a fur-only figure.
export function skinTriangle(count = 3) {
  const mesh = movingTriangle();
  const start = Math.ceil(triangle().byteLength / 4) * 4;
  const trailer = start + 8 + count * 4;
  const bytes = new ArrayBuffer(mesh.byteLength + trailer - start);
  const copy = new Uint8Array(bytes);
  copy.set(new Uint8Array(mesh, 0, start));
  copy.set(new Uint8Array(mesh, start), trailer);
  const view = new DataView(bytes);
  view.setUint32(0, 0x42464d33);
  view.setUint32(start, count ? 3 - count : 0, true);
  view.setUint32(start + 4, count, true);
  const uv = [[6000, 6000], [59000, 6000], [6000, 59000]];
  for (let i = 0; i < count; i++) {
    view.setUint16(start + 8 + 4 * i, uv[i][0], true);
    view.setUint16(start + 10 + 4 * i, uv[i][1], true);
  }
  return bytes;
}
