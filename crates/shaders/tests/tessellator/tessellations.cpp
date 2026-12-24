// Writes `tessellations.bin`: patches of every kind with what Microsoft's reference tessellator makes of them. It is
// built with the reference as Mesa carries it (src/gallium/auxiliary/tessellator, MIT):
//
//   c++ -O1 -std=c++17 -I <mesa>/src/gallium/auxiliary/tessellator -I <mesa>/src -I <mesa>/include \
//       tessellations.cpp <mesa>/src/gallium/auxiliary/tessellator/tessellator.cpp && ./a.out tessellations.bin
//
// A patch is 13 words, least byte first: the domain, the partitioning and the output as `tessellator.wgsl` numbers
// them, its six factors' bits (a triangle's edges, a place unused, its inner factor and another unused; a quad's
// edges and inner factors; an isoline's density and detail), how many points and indices it has, and the 64-bit
// FNV-1a hash, low word first, of the points' u and v bits and then the indices, taken a word at a time.
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <initializer_list>
#include "tessellator.hpp"

namespace {

uint64_t state = 1;

uint32_t below(uint32_t n) {
  state = state * 6364136223846793005u + 1442695040888963407u;
  return uint32_t((state >> 33) % n);
}

uint32_t bits(float v) {
  uint32_t w;
  std::memcpy(&w, &v, 4);
  return w;
}

// A factor: mostly small, whole or not; now and then as large as they go, or one a rule of its own is for.
float factor(uint32_t most) {
  const float odd[] = { 0.0f, -1.0f, NAN, INFINITY, 1e-40f, 0.5f, 1.0f, 1.0000001f, 2.0f, 63.0f, 63.5f, 64.0f, 65.0f, 1000.0f };
  switch (below(12)) {
    case 0: return odd[below(sizeof(odd) / sizeof(odd[0]))];
    case 1: return 1.0f + float(below(63 * 64)) / 64.0f;
    case 2: case 3: case 4: return float(1 + below(most));
    default: return 1.0f + float(below(most * 4096)) / 4096.0f;
  }
}

// An inner factor, held to what keeps a patch small.
float inner(uint32_t most) {
  float v = factor(most);
  return std::isfinite(v) && v > float(4 * most) ? float(most) : std::isinf(v) ? 1.0f : v;
}

void write(FILE* f, uint32_t w) {
  const uint8_t bytes[] = { uint8_t(w), uint8_t(w >> 8), uint8_t(w >> 16), uint8_t(w >> 24) };
  fwrite(bytes, 1, 4, f);
}

void patch(FILE* f, uint32_t domain, uint32_t partitioning, uint32_t output, const float (&v)[6]) {
  const PIPE_TESSELLATOR_PARTITIONING partitionings[] = {
    PIPE_TESSELLATOR_PARTITIONING_INTEGER, PIPE_TESSELLATOR_PARTITIONING_POW2,
    PIPE_TESSELLATOR_PARTITIONING_FRACTIONAL_ODD, PIPE_TESSELLATOR_PARTITIONING_FRACTIONAL_EVEN };
  const PIPE_TESSELLATOR_OUTPUT_PRIMITIVE outputs[] = {
    PIPE_TESSELLATOR_OUTPUT_POINT, PIPE_TESSELLATOR_OUTPUT_LINE,
    PIPE_TESSELLATOR_OUTPUT_TRIANGLE_CW, PIPE_TESSELLATOR_OUTPUT_TRIANGLE_CCW };
  CHWTessellator t;
  t.Init(partitionings[partitioning], outputs[output]);
  switch (domain) {
    case 0: t.TessellateTriDomain(v[0], v[1], v[2], v[4]); break;
    case 1: t.TessellateQuadDomain(v[0], v[1], v[2], v[3], v[4], v[5]); break;
    default: t.TessellateIsoLineDomain(v[0], v[1]); break;
  }
  uint64_t hash = 0xcbf29ce484222325u;
  auto take = [&](uint32_t w) { hash = (hash ^ w) * 0x100000001b3u; };
  DOMAIN_POINT* points = t.GetPoints();
  for (int p = 0; p < t.GetPointCount(); p++) {
    take(bits(points[p].u));
    take(bits(points[p].v));
  }
  for (int i = 0; i < t.GetIndexCount(); i++)
    take(uint32_t(t.GetIndices()[i]));
  for (uint32_t w : { domain, partitioning, output }) write(f, w);
  for (float w : v) write(f, bits(w));
  for (uint32_t w : { uint32_t(t.GetPointCount()), uint32_t(t.GetIndexCount()), uint32_t(hash), uint32_t(hash >> 32) }) write(f, w);
}

}

int main(int, char** argv) {
  FILE* f = fopen(argv[1], "wb");
  if (!f) return 1;
  for (uint32_t partitioning = 0; partitioning < 4; partitioning++) {
    // Lines of every number of segments and between each two, a line's own and across the patch.
    for (uint32_t n = 1; n <= 64; n++) {
      for (float part : { 0.0f, 0.3125f }) {
        const float along[6] = { float(1 + n % 3), float(n) + part };
        patch(f, 2, partitioning, n % 2, along);
        const float across[6] = { float(n) + part, float(1 + n % 3) };
        patch(f, 2, partitioning, (n + 1) % 2, across);
      }
      // A triangle and a quad with an edge of so many, each edge in turn, about a small ring.
      float one[6] = { 3.5f, 2.0f, 3.0f, 1.5f, float(1 + n % 5), float(1 + n % 7) };
      one[n % 3] = float(n);
      patch(f, 0, partitioning, 2 + n % 2, one);
      one[n % 3] = 2.0f;
      one[n % 4] = float(n) + 0.5f;
      patch(f, 1, partitioning, 2 + n % 2, one);
    }
    for (uint32_t output = 0; output < 4; output++) {
      // Patches at factor one or below, and with one factor past it, which are cut apart from the others.
      const float least[][6] = {
        { 1, 1, 1, 1, 1, 1 }, { 0.5f, 0.5f, 0.5f, 0.5f, 0.5f, 0.5f }, { 1, 1, 1, 1, 0, -1 }, { 1, 1, 1, 1, NAN, 1 },
        { 1, 1, 1, 1, 1, NAN }, { 1, 1, 1, 1, 1.5f, 1 }, { 1, 1, 1, 1, 1, 1.5f }, { 1, 1, 1, 1, 1.5f, 1.5f },
        { 1.5f, 1, 1, 1, 1, 1 }, { 1, 1.5f, 1, 1, 1, 1 }, { 1, 1, 1.5f, 1, 1, 1 }, { 1, 1, 1, 1.5f, 1, 1 },
        { 2, 2, 2, 2, 1, 1 }, { 2, 2, 2, 2, 2, 2 }, { 3, 3, 3, 3, 1, 4 }, { 3, 3, 3, 3, 4, 1 },
      };
      for (const float (&v)[6] : least) {
        patch(f, 1, partitioning, output, v);
        const float triangle[6] = { v[0], v[1], v[2], 0, v[4], 0 };
        patch(f, 0, partitioning, output, triangle);
      }
      for (int k = 0; k < 40; k++) {
        float v[6] = { factor(7), factor(7), factor(7), factor(7), inner(7), inner(7) };
        if (output < 2) patch(f, 2, partitioning, output, v);
        v[5] = 0.0f;
        const float edge = v[3];
        v[3] = 0.0f;
        patch(f, 0, partitioning, output, v);
        v[3] = edge;
        v[5] = inner(7);
        patch(f, 1, partitioning, output, v);
      }
    }
    // Each factor in turn at the bound past one that cuts a patch apart from the others, and at the next float, which
    // rounds up, the others one.
    for (uint32_t past : { 0x3f800040u, 0x3f800041u }) {
      for (int k = 0; k < 6; k++) {
        float v[6] = { 1, 1, 1, 1, 1, 1 };
        std::memcpy(&v[k], &past, 4);
        patch(f, 1, partitioning, 2, v);
        if (k == 3 || k == 5) continue;
        v[3] = v[5] = 0;
        patch(f, 0, partitioning, 2, v);
      }
    }
    // A ring of about 40 segments inside edges of the most: each split of an edge past the first comes between two of
    // the ring's.
    const float wide[6] = { 64, 63, 64, 0, 40, 0 };
    patch(f, 0, partitioning, 2, wide);
  }
  // An inner factor past the most.
  const float past[6] = { 2, 2, 2, 0, 65, 0 };
  patch(f, 0, 0, 2, past);
  return fclose(f);
}
