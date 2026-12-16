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
