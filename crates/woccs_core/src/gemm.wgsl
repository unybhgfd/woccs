struct MatrixDimensions {
  M: u32,
  K: u32,
  N: u32,
};

@group(0) @binding(0) var<uniform> dims: MatrixDimensions;
@group(0) @binding(1) var<storage, read> matrixA: array<f32>;
@group(0) @binding(2) var<storage, read> matrixB: array<f32>;
@group(0) @binding(3) var<storage, read_write> matrixC: array<f32>;

@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
  let row = global_id.y;
  let col = global_id.x;

  if (row >= dims.M || col >= dims.N) {
    return;
  }

  var sum: f32 = 0.0;
  for (var k: u32 = 0u; k < dims.K; k = k + 1u) {
    let indexA = row * dims.K + k;
    let indexB = k * dims.N + col;
    sum = sum + matrixA[indexA] * matrixB[indexB];
  }

  let indexC = row * dims.N + col;
  matrixC[indexC] = sum;
}
