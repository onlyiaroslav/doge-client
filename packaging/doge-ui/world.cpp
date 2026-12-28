// The world behind Doge Client's menus: a voxel land at sundown, path traced into a cube map.
// world FACE_SIZE SPP OUT.bin            six faces, WebGPU's cube order, RGB f32 linear
// world view W H SPP YAW PITCH FOV OUT.bin   one picture, for looking at it while it is made
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <random>
#include <thread>
#include <vector>
using namespace std;
typedef float F;
struct V { F x, y, z; };
static V operator+(V a, V b) { return {a.x + b.x, a.y + b.y, a.z + b.z}; }
static V operator-(V a, V b) { return {a.x - b.x, a.y - b.y, a.z - b.z}; }
static V operator*(V a, F k) { return {a.x * k, a.y * k, a.z * k}; }
static V operator*(V a, V b) { return {a.x * b.x, a.y * b.y, a.z * b.z}; }
static F dot(V a, V b) { return a.x * b.x + a.y * b.y + a.z * b.z; }
static V norm(V a) { return a * (1 / sqrtf(dot(a, a))); }
static V cross(V a, V b) { return {a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x}; }
static V mix(V a, V b, F t) { t = min(1.f, max(0.f, t)); return a * (1 - t) + b * t; }
static F smooth(F a, F b, F x) { x = min(1.f, max(0.f, (x - a) / (b - a))); return x * x * (3 - 2 * x); }
static V hexc(int h) { auto l = [](int v) { return powf(v / 255.f, 2.2f); }; return {l(h >> 16 & 255), l(h >> 8 & 255), l(h & 255)}; }

const int X = 512, Y = 200, Z = 512;
static vector<unsigned char> g(X *Y *Z), dist_(X *Y *Z);
static inline size_t at(int x, int y, int z) { return (size_t)y * X * Z + z * X + x; }
enum { AIR, GRASS, GRASS2, DIRT, STONE, STONE2, SNOW, SAND, WATER, WOOD, GOLDLEAF, REDLEAF, PINKLEAF, PINE, CLOUD, PLANK, ROOF, WINDOW, LAMP, FLOWER, FLOWER2, PATH, FUR, FURDARK, CREAM, EARIN, INK, WHITE, COLLAR, TAG, FALL, POST, TALLGRASS, MATS };
static V alb[MATS]; static V emit[MATS];
static void mats() {
  auto s = [](int m, int h) { alb[m] = hexc(h); };
  s(GRASS, 0x7fae3e); s(GRASS2, 0x93bd45); s(DIRT, 0x7a4f30); s(STONE, 0x7c7a86); s(STONE2, 0x6a6876); s(SNOW, 0xf3f1fb);
  s(SAND, 0xe6cf95); s(WATER, 0x1d4f74); s(WOOD, 0x5d3b24); s(GOLDLEAF, 0xf0a72a); s(REDLEAF, 0xd9582a); s(PINKLEAF, 0xf08fb0);
  s(PINE, 0x2f6b4a); s(CLOUD, 0xfdf4f4); s(PLANK, 0xa9743f); s(ROOF, 0x8e3b2f); s(WINDOW, 0xffd27a); s(LAMP, 0xffc45a);
  s(FLOWER, 0xffe14d); s(FLOWER2, 0xff6f91); s(PATH, 0xc79f66); s(FUR, 0xe58a2b); s(FURDARK, 0x4a2c12); s(CREAM, 0xfff0d2);
  s(EARIN, 0xa8521f); s(INK, 0x17110c); s(WHITE, 0xffffff); s(COLLAR, 0xd3261d); s(TAG, 0xffc928); s(FALL, 0xbfe6f5); s(POST, 0x3d2a1c); s(TALLGRASS, 0x8fc043);
  emit[WINDOW] = V{1.0, .47, .09} * 1.25f; emit[LAMP] = V{1.0, .27, .03} * 1.35f;
}
static F hash2(int x, int z, int s) { unsigned h = x * 374761393u + z * 668265263u + s * 2147483647u; h = (h ^ (h >> 13)) * 1274126177u; h ^= h >> 16; return (h & 0xffffff) / F(0x1000000); }
static F vnoise(F x, F z, int s) { int a = floorf(x), b = floorf(z); F u = x - a, v = z - b; u = u * u * (3 - 2 * u); v = v * v * (3 - 2 * v);
  F p = hash2(a, b, s), q = hash2(a + 1, b, s), r = hash2(a, b + 1, s), t = hash2(a + 1, b + 1, s); return (p + (q - p) * u) * (1 - v) + (r + (t - r) * u) * v; }
static F fbm(F x, F z, int s, int o = 5) { F a = .5, r = 0; for (int i = 0; i < o; i++) { r += a * vnoise(x, z, s + i); x *= 2; z *= 2; a *= .5; } return r; }
static void put(int x, int y, int z, int m) { if (x >= 0 && y >= 0 && z >= 0 && x < X && y < Y && z < Z) g[at(x, y, z)] = m; }
static int get(int x, int y, int z) { return x >= 0 && y >= 0 && z >= 0 && x < X && y < Y && z < Z ? g[at(x, y, z)] : 0; }
const int CX = 256, CZ = 256, SEA = 34, HOME = 62;
static V EYE = {CX + .5f, HOME + 17.2f, CZ + .5f};
struct Light { V p, c; };
static vector<Light> lights;
static int ground[X][Z];

static F height(F x, F z) {
  F dx = x - CX, dz = z - CZ, r = sqrtf(dx * dx + dz * dz), a = atan2f(dx, dz) * 57.29578f; // 0 ahead (+z), + right
  F n = fbm(x / 70, z / 70, 11), rough = fbm(x / 22, z / 22, 40, 3);
  // The hill everybody stands on, with the doge's ledge ahead.
  F hill = HOME * (1 - smooth(26, 96, r + (n - .5f) * 40)) ;
  // The lake lies ahead and to the left; hills behind it, mountains far right and behind.
  F lake = smooth(-125, -85, a) * (1 - smooth(40, 78, a)) * smooth(40, 80, r) * (1 - smooth(150, 250, r + (rough - .5f) * 40));
  F land = 40 + n * 34 + rough * 8;
  F mount = smooth(130, 250, r) * (14 + 120 * powf(fbm(x / 58 + 9, z / 58, 77, 4), 1.5f)) * (.55f + .45f * smooth(20, 100, fabsf(a)));
  F h = land * (1 - lake) + (SEA - 9 + n * 6) * lake;
  h = max(h + mount * (1 - lake * .9f), hill + rough * 2.f * smooth(8, 20, r));
  if (r < 30) h = h + (HOME - h) * (1 - smooth(18, 30, r));
  return h;
}
static void tree(int x, int y, int z, int kind, int seed, F size = 1) {
  mt19937 rg(seed); auto U = [&] { return (rg() & 0xffff) / 65536.f; };
  if (kind == PINE) { int h = 13 * size + U() * 6; for (int i = 0; i < 4; i++) put(x, y + i, z, WOOD);
    for (int i = 3; i < h; i++) { F r = (h - i) * .34f * ((i % 3) ? 1.f : .72f) + .4f; for (int a = -5; a <= 5; a++) for (int b = -5; b <= 5; b++) if (a * a + b * b <= r * r) put(x + a, y + i, z + b, i > h - 3 ? PINE : PINE); } return; }
  int h = 7 * size + U() * 4; for (int i = 0; i < h + 2; i++) { put(x, y + i, z, WOOD); if (size > .9f) { put(x + 1, y + i, z, WOOD); put(x, y + i, z + 1, WOOD); put(x + 1, y + i, z + 1, WOOD); } }
  for (int b = 0; b < 5; b++) { F ox = (U() - .5f) * 7 * size, oz = (U() - .5f) * 7 * size, oy = h + U() * 5 * size, r = (3.4f + U() * 2.2f) * size;
    for (int i = -7; i <= 7; i++) for (int j = -7; j <= 7; j++) for (int k = -7; k <= 7; k++) { F d = sqrtf(i * i + j * j * 1.5f + k * k); if (d < r + (U() - .5f) * 1.1f) { int px = x + ox + i, py = y + oy + j, pz = z + oz + k; if (get(px, py, pz) != WOOD) put(px, py, pz, kind); } } }
}
static void lamp(int x, int y, int z) { for (int i = 0; i < 6; i++) put(x, y + i, z, POST); put(x, y + 6, z, LAMP); put(x, y + 7, z, POST); lights.push_back({{x + .5f, y + 6.5f, z + .5f}, V{1.f, .56f, .2f} * 26.f}); }
static void house(int x, int y, int z, int w, int d, int turn, int roof = ROOF) {
  for (int i = 0; i < w; i++) for (int k = 0; k < d; k++) { for (int j = -8; j < 0; j++) if (!get(x + i, y + j, z + k)) put(x + i, y + j, z + k, STONE); for (int j = 0; j < 8; j++) { bool e = i == 0 || k == 0 || i == w - 1 || k == d - 1; if (e) { bool corner = (i == 0 || i == w - 1) && (k == 0 || k == d - 1);
      bool win = j >= 3 && j <= 5 && !corner && ((i % 4 == 2) || i == 0 || i == w - 1) && ((k % 4 == 2) || k == 0 || k == d - 1); put(x + i, y + j, z + k, corner || j == 0 ? WOOD : win ? WINDOW : PLANK); } } }
  int half = (turn ? w : d) / 2 + 1; for (int s = 0; s <= half; s++) for (int l = -1; l <= (turn ? d : w); l++) for (int side = 0; side < 2; side++) { int c = side ? (turn ? w : d) - s : s - 1; if (turn) { put(x + c, y + 8 + s - 1, z + l, roof); if (l == 0 || l == d - 1) for (int q = 8; q < 8 + s - 1; q++) put(x + c, y + q, z + l, PLANK); } else { put(x + l, y + 8 + s - 1, z + c, roof); if (l == 0 || l == w - 1) for (int q = 8; q < 8 + s - 1; q++) put(x + l, y + q, z + c, PLANK); } }
  lights.push_back({{x + w / 2.f, y + 4.f, z - 2.5f}, V{1.f, .55f, .2f} * 14.f});
}
static void island(int cx, int cy, int cz, F r, int seed, bool home) {
  for (int i = -r - 3; i <= r + 3; i++) for (int k = -r - 3; k <= r + 3; k++) { F d = sqrtf(i * i + k * k) / r + (fbm((cx + i) / 9.f, (cz + k) / 9.f, seed, 3) - .45f) * .7f; if (d >= 1) continue;
    int top = cy + (1 - d) * 3.2f * vnoise((cx + i) / 7.f, (cz + k) / 7.f, seed + 9), low = (1 - d * d) * r * (1.0f + .7f * vnoise((cx + i) / 3.f, (cz + k) / 3.f, seed + 5));
    for (int j = cy - low; j <= top; j++) put(cx + i, j, cz + k, j == top ? (hash2(cx + i, cz + k, 3) > .5f ? GRASS : GRASS2) : j > top - 3 ? DIRT : hash2(i, k + j * 7, 5) > .4f ? STONE : STONE2);
    ground[cx + i][cz + k] = top; }
  mt19937 rg(seed); for (int t = 0; t < r * .8f; t++) { F a = (rg() % 628) / 100.f, q = r * (.35f + .4f * (rg() % 100) / 100.f); int x = cx + cosf(a) * q, z = cz + sinf(a) * q; int y = cy + 4; while (y > cy - 6 && !get(x, y, z)) y--; if (get(x, y, z) != GRASS && get(x, y, z) != GRASS2) continue; int kinds[3] = {GOLDLEAF, PINKLEAF, REDLEAF}; tree(x, y + 1, z, kinds[(rg() >> 5) % 3], rg(), .62f); }
  if (home) { house(cx - 5, cy + 2, cz - 6, 11, 9, 0); lamp(cx + 8, cy + 2, cz - 7); }
}
static void waterfall(int x, int y, int z, int w) { for (int i = 0; i < w; i++) for (int j = y; j > SEA; j--) for (int k = 0; k < 2; k++) if ((!get(x + i, j, z + k) || get(x + i, j, z + k) == WATER) && (hash2(x + i, j / 5, 3) > .13f)) put(x + i, j, z + k, FALL); for (int i = -5; i < w + 5; i++) for (int k = -5; k < 6; k++) if (hash2(x + i, z + k, 8) > .35f && i * i / 25.f + k * k / 25.f < 1.6f) put(x + i, SEA + 1, z + k, FALL); }

static const char *HEAD[15] = {"..aa........aa..", ".abba......abba.", ".abcba....abcba.", ".abbbbaaaabbbba.", ".abbbbbbbbbbbba.", "abbddbbbbbbddbba", "abbefdbbbbdefbba", "abbffddddddffbba", "abddddffffddddba", "addddddffdddddda", ".adddfdffdfddda.", ".addddfddfdddda.", "..agggggggggga..", "..abbddhhddbba..", "................"};
static int fur(char c) { switch (c) { case 'a': return FURDARK; case 'b': return FUR; case 'c': return EARIN; case 'd': return CREAM; case 'e': return WHITE; case 'f': return INK; case 'g': return COLLAR; case 'h': return TAG; } return AIR; }
/** The doge sitting, looking at the eye: `x`, `y`, `z` is the middle of its feet. It faces -z. */
static void doge(int ox, int oy, int oz) {
  auto p = [&](int x, int y, int z, int m) { put(ox + x - 8, oy + y, oz + z, m); };
  auto box = [&](int x0, int x1, int y0, int y1, int z0, int z1, int m) { for (int x = x0; x <= x1; x++) for (int y = y0; y <= y1; y++) for (int z = z0; z <= z1; z++) p(x, y, z, m); };
  // The haunches and the back.
  box(1, 14, 0, 6, 5, 12, FUR); box(2, 13, 7, 9, 5, 12, FUR); box(3, 12, 10, 13, 3, 10, FUR); box(2, 13, 0, 0, 3, 13, FUR);
  box(0, 0, 1, 4, 6, 11, FUR); box(15, 15, 1, 4, 6, 11, FUR);
  // The chest and the front legs, with cream paws.
  box(3, 12, 5, 13, 2, 5, FUR); box(4, 11, 4, 13, 1, 2, CREAM); box(3, 6, 0, 6, 1, 4, FUR); box(9, 12, 0, 6, 1, 4, FUR); box(3, 6, 0, 1, 0, 3, CREAM); box(9, 12, 0, 1, 0, 3, CREAM);
  box(4, 5, 2, 3, 1, 1, CREAM); box(10, 11, 2, 3, 1, 1, CREAM);
  box(0, 3, 0, 1, 2, 6, CREAM); box(12, 15, 0, 1, 2, 6, CREAM);
  // The tail, curled up beside it.
  box(14, 17, 5, 7, 11, 13, FUR); box(16, 18, 7, 12, 11, 13, FUR); box(13, 17, 11, 14, 11, 13, FUR); box(13, 14, 9, 11, 11, 13, CREAM); box(15, 15, 8, 10, 11, 13, CREAM);
  // The head (doge.cpp's), its face towards -z.
  int hy = 13, F0 = 1;
  for (int r = 0; r < 15; r++) for (int x = 0; x < 16; x++) { char c = HEAD[r][x]; if (c == '.') continue; int y = hy + 14 - r - 1; bool ear = r < 4; int m = fur(c);
    if (c == 'a') { for (int z = F0 + 1; z <= F0 + 4; z++) p(x, y, z, FURDARK); if (!ear) for (int z = F0 + 5; z <= F0 + 8; z++) p(min(14, max(1, x)), y, z, FUR); continue; }
    for (int z = F0; z <= F0 + (ear ? 3 : 9); z++) p(x, y, z, z == F0 || c == 'g' ? m : FUR);
    if (c == 'c') p(x, y, F0, AIR), p(x, y, F0 + 1, EARIN);
    if (r >= 8 && r <= 11 && x >= 4 && x <= 11 && c != 'b') p(x, y, F0 - 1, m);
    if (c == 'f' && (r == 8 || r == 9) && x >= 6 && x <= 9) p(x, y, F0 - 2, INK);
    if (c == 'g') p(x, y, F0 - 1, COLLAR);
    if (c == 'h') p(x, y, F0 - 1, TAG), p(x, y, F0 - 2, TAG); }
}
const int DX = 0, DZ = 33; // where the doge sits, from the eye
static void build() {
  for (int x = 0; x < X; x++) for (int z = 0; z < Z; z++) { F hf = height(x, z); int h = min(Y - 40, max(2, (int)hf)); F slope = max(fabsf(height(x + 2, z) - hf), fabsf(height(x, z + 2) - hf)); ground[x][z] = h; F v = hash2(x, z, 1), broad = vnoise(x / 9.f, z / 9.f, 21);
    int snow = 96 + 14 * vnoise(x / 13.f, z / 13.f, 31);
    for (int y = 0; y <= h; y++) { int m = STONE; if (y == h) m = h <= SEA + 1 ? SAND : h > snow ? SNOW : slope > 4.6f ? (v > .5f ? STONE : STONE2) : (broad + v * .3f > .62f ? GRASS2 : GRASS); else if (y > h - 4) m = h > snow ? (y > h - 2 ? SNOW : STONE) : slope > 4.6f ? STONE : h <= SEA + 1 ? SAND : DIRT; else m = hash2(x + y * 31, z, 2) > .45f ? STONE : STONE2; put(x, y, z, m); }
    for (int y = h + 1; y <= SEA; y++) put(x, y, z, WATER); }
  // A path from the doge down to the lake, with lamps.
  // Trees: few on the hill, more further away.
  mt19937 rg(5); for (int i = 0; i < 2600; i++) { int x = 6 + rg() % (X - 12), z = 6 + rg() % (Z - 12); F dx = x - CX, dz = z - CZ, r = sqrtf(dx * dx + dz * dz), a = atan2f(dx, dz) * 57.29578f; int h = ground[x][z], m = get(x, h, z); int s = rg();
    if (r < 27 || (m != GRASS && m != GRASS2)) continue; if (fbm(x / 34.f, z / 34.f, 90, 3) < .47f) continue; if (r < 85 && fabsf(a) < 62) { if (r < 62) continue; }
    F q = vnoise(x / 24.f, z / 24.f, 61); int kind = h > 74 ? PINE : q < .34f ? GOLDLEAF : q < .52f ? REDLEAF : q < .68f ? PINKLEAF : PINE; tree(x, h + 1, z, kind, s, r > 90 ? .8f : 1.f); }
  // Grass and flowers near the eye.
  for (int x = CX - 60; x < CX + 60; x++) for (int z = CZ - 60; z < CZ + 60; z++) { int h = ground[x][z], m = get(x, h, z); if (m != GRASS && m != GRASS2) continue; if (get(x, h + 1, z)) continue; F v = hash2(x, z, 77), p = vnoise(x / 5.f, z / 5.f, 78); if (v < .09f * p * 2) put(x, h + 1, z, TALLGRASS); else if (v > .985f) put(x, h + 1, z, p > .5f ? FLOWER : FLOWER2); }
  // Clear where the doge sits, and the doge.
  for (int x = -14; x <= 14; x++) for (int z = -10; z <= 18; z++) for (int y = 1; y < 40; y++) put(CX + DX + x, HOME + y, CZ + DZ + z, AIR);
  for (int x = -14; x <= 14; x++) for (int z = -10; z <= 18; z++) { put(CX + DX + x, HOME, CZ + DZ + z, hash2(x, z, 4) > .45f ? GRASS : GRASS2); for (int y = HOME - 1; y > 0 && !get(CX + DX + x, y, CZ + DZ + z); y--) put(CX + DX + x, y, CZ + DZ + z, y > HOME - 4 ? DIRT : STONE); F v = hash2(x, z, 99); if (fabs((float)x) > 10 || z < -4 || z > 15) { if (v < .10f) put(CX + DX + x, HOME + 1, CZ + DZ + z, TALLGRASS); else if (v > .965f) put(CX + DX + x, HOME + 1, CZ + DZ + z, v > .982f ? FLOWER : FLOWER2); } }
  doge(CX + DX, HOME + 1, CZ + DZ);
  lamp(CX + DX + 14, HOME + 1, CZ + DZ + 6);
  // A camp fire before it.
  { int fx = CX + DX - 11, fz = CZ + DZ - 6, fy = HOME + 1; for (int i = -2; i <= 2; i++) { put(fx + i, fy, fz, WOOD); put(fx, fy, fz + i, WOOD); } for (int i = -3; i <= 3; i++) for (int k = -3; k <= 3; k++) if (i * i + k * k >= 8 && i * i + k * k <= 11) put(fx + i, fy, fz + k, STONE); const int hs[5][5] = {{0,1,1,0,0},{1,2,3,1,0},{0,3,5,3,1},{0,2,3,2,0},{0,0,1,0,0}}; for (int i = 0; i < 5; i++) for (int k = 0; k < 5; k++) for (int j = 0; j < hs[i][k]; j++) put(fx + i - 2, fy + 1 + j, fz + k - 2, j < 2 ? LAMP : WINDOW); lights.push_back({{fx + 1.5f, fy + 5.5f, fz - 1.5f}, V{1.f, .50f, .16f} * 42.f}); }
  // Islands in the air, one with a house and a waterfall.
  auto around = [&](F deg, F r, int &x, int &z) { x = CX + sinf(deg / 57.29578f) * r; z = CZ + cosf(deg / 57.29578f) * r; };
  int x, z; around(-24, 128, x, z); island(x, 108, z, 21, 301, true); waterfall(x - 13, 107, z - 13, 4);
  around(-52, 150, x, z); island(x, 126, z, 13, 302, false); around(24, 158, x, z); island(x, 132, z, 15, 303, false); waterfall(x - 4, 130, z - 13, 3);
  around(-5, 178, x, z); island(x, 142, z, 9, 304, false); around(140, 120, x, z); island(x, 112, z, 18, 305, true); around(-130, 135, x, z); island(x, 122, z, 16, 306, false); around(178, 160, x, z); island(x, 138, z, 14, 307, false);
  // A village on the shore.
  for (F d : {-66.f, -58.f, -49.f, -74.f, 52.f, 60.f, 160.f, -160.f}) for (F r = 60; r < 200; r += 2) { around(d, r, x, z); if (r > 90 && ground[x][z] > SEA + 2 && ground[x][z] < SEA + 22) { int h = ground[x + 5][z + 4]; for (int i = -1; i < 13; i++) for (int k = -1; k < 11; k++) for (int j = 1; j < 22; j++) put(x + i, h + j, z + k, AIR); house(x, h + 1, z, 11, 9, ((int)d & 2) != 0, d < -55 ? 0 + ROOF : ROOF); lamp(x - 3, ground[max(0, x - 3)][z] + 1, z - 3); break; } }
  // Clouds: flat puffs of big blocks.
  for (int cx = 0; cx < X / 6; cx++) for (int cz = 0; cz < Z / 6; cz++) { F n = fbm(cx / 7.f, cz / 5.f, 404, 3) * 1.08f; F r = hypotf(cx * 6 - CX, cz * 6 - CZ); if (r > 250) continue; int t = n > .66f ? 4 : n > .62f ? 3 : n > .585f ? 2 : n > .56f ? 1 : 0; if (r < 95) t = 0; for (int j = 0; j < t; j++) for (int a = 0; a < 6; a++) for (int b = 0; b < 6; b++) for (int c = 0; c < 5; c++) put(cx * 6 + a, 170 + j * 5 + c - (j == 0 && t > 2 ? 0 : 0), cz * 6 + b, CLOUD); }
}
static void distances() { // how many voxels around are free, up to 24 (Chebyshev)
  for (size_t i = 0; i < g.size(); i++) dist_[i] = g[i] ? 0 : 24;
  auto pass = [&](int dir) { int x0 = dir > 0 ? 0 : X - 1; (void)x0; for (int yy = 0; yy < Y; yy++) { int y = dir > 0 ? yy : Y - 1 - yy; for (int zz = 0; zz < Z; zz++) { int z = dir > 0 ? zz : Z - 1 - zz; for (int xx = 0; xx < X; xx++) { int x = dir > 0 ? xx : X - 1 - xx; unsigned char &d = dist_[at(x, y, z)]; if (!d) continue; int m = d;
      for (int a = -1; a <= 1; a++) for (int b = -1; b <= 1; b++) for (int c = -1; c <= 1; c++) { int o = a * 9 + b * 3 + c; if (dir > 0 ? o >= 0 : o <= 0) continue; int q = y + a, r = z + b, s = x + c; if (q < 0 || r < 0 || s < 0 || q >= Y || r >= Z || s >= X) continue; m = min(m, dist_[at(s, q, r)] + 1); } d = m; } } } };
  pass(1); pass(-1);
}
struct Hit { F t; V p, n; int m; int id[3]; F u, v; };
static bool cast(V o, V d, Hit &h, F tmax, bool shadow = false) {
  F O[3] = {o.x, o.y, o.z}, D[3] = {d.x, d.y, d.z}; const F S[3] = {X, Y, Z}; F t = 0; int ax = -1;
  for (int i = 0; i < 3; i++) { if (fabsf(D[i]) < 1e-9f) D[i] = 1e-9f; F a = (0 - O[i]) / D[i], b = (S[i] - O[i]) / D[i]; if (a > b) swap(a, b); if (a > t) t = a, ax = i; tmax = min(tmax, b); }
  if (t >= tmax) return false;
  F inv[3] = {1 / D[0], 1 / D[1], 1 / D[2]}; int I[3];
  for (int i = 0; i < 3; i++) I[i] = min((int)S[i] - 1, max(0, (int)floorf(O[i] + D[i] * (t + 1e-4f))));
  for (int guard = 0; guard < 4000; guard++) {
    size_t w = at(I[0], I[1], I[2]); int m = g[w];
    if (m && !(shadow && m == CLOUD) && ax >= 0) { h.t = t; h.m = m; F N[3] = {0, 0, 0}; N[ax] = D[ax] > 0 ? -1 : 1; h.n = {N[0], N[1], N[2]}; h.p = o + d * t; F P[3] = {h.p.x - I[0], h.p.y - I[1], h.p.z - I[2]}; h.u = P[(ax + 1) % 3]; h.v = P[(ax + 2) % 3]; h.id[0] = I[0]; h.id[1] = I[1]; h.id[2] = I[2]; return true; }
    int k = m ? 0 : max(0, (int)dist_[w] - 1); // free cube of half side k around this voxel
    F tn = 1e30f; int an = 0; for (int i = 0; i < 3; i++) { F edge = D[i] > 0 ? I[i] + 1 + k : I[i] - k; F ti = (edge - O[i]) * inv[i]; if (ti < tn) tn = ti, an = i; }
    t = max(t, tn); ax = an; if (t >= tmax) return false;
    for (int i = 0; i < 3; i++) if (i == an) I[i] = D[i] > 0 ? I[i] + 1 + k : I[i] - k - 1; else { int q = (int)floorf(O[i] + D[i] * t); I[i] = min(I[i] + k, max(I[i] - k, q)); }
    if (I[an] < 0 || I[an] >= S[an]) return false;
  }
  return false;
}
static const F SUN_AZ = 109 / 57.29578f, SUN_EL = 17 / 57.29578f;
static V SUN = {sinf(SUN_AZ) * cosf(SUN_EL), sinf(SUN_EL), cosf(SUN_AZ) * cosf(SUN_EL)};
static V sky(V d, bool see) {
  F e = d.y, s = max(0.f, dot(norm({d.x, 0, d.z}), norm({SUN.x, 0, SUN.z}))), w = .5f + .5f * dot(norm({d.x, 0, d.z}), norm({SUN.x, 0, SUN.z}));
  V horizon = mix(V{.42, .25, .52}, V{1.55, .74, .24}, w * w), mid = mix(V{.20, .15, .42}, V{.95, .38, .34}, w * w * .9f), top = {.035, .045, .17};
  V c = mix(mix(horizon, mid, smooth(-.02, .26, e)), top, smooth(.10, .78, e));
  F q = max(0.f, dot(d, SUN)); c = c + V{1.0, .50, .16} * (powf(q, 12) * .55f + powf(q, 90) * 1.2f) * (.6f + .4f * s);
  if (see) { if (q > .9965f) c = V{9, 6.2, 3.0}; else if (q > .9945f) c = mix(c, V{9, 6.2, 3.0}, (q - .9945f) / .002f);
    if (e > .25f) { // stars, square ones
      F az = atan2f(d.x, d.z) * 46, el = asinf(e) * 46; int a = floorf(az), b = floorf(el); if (hash2(a, b, 500) > .985f && fabsf(az - a - .5f) < .11f && fabsf(el - b - .5f) < .11f) c = c + V{.9, .85, 1.0} * smooth(.25, .6, e) * (.3f + .9f * hash2(a, b, 501)); } }
  return c;
}
static V trace(V o, V d, mt19937 &rg, V *first, F *depth) {
  uniform_real_distribution<F> U(0, 1); V L = {0, 0, 0}, T = {1, 1, 1}; bool spec = true;
  for (int b = 0; b < 5; b++) { Hit h; bool hit = cast(o, d, h, 1e9f); if (!hit) { L = L + T * sky(d, spec); if (!b && depth) *depth = 0; break; }
    // Haze: the far land fades into the sky behind it.
    F fog = 1 - expf(-powf(h.t / 330.f, 1.7f)); if (h.m == CLOUD) fog = 1 - expf(-h.t / 420.f); if (b == 0) { V hd = d; hd.y = max(.02f, hd.y * .5f); hd = norm(hd); L = L + T * sky(hd, false) * fog; T = T * (1 - fog); }
    unsigned hs = (h.id[0] * 73856093u) ^ (h.id[1] * 19349663u) ^ (h.id[2] * 83492791u); hs ^= hs >> 13; F r = ((hs >> 7) % 97) / 96.f; V a = alb[h.m];
    F e = min(min(h.u, 1 - h.u), min(h.v, 1 - h.v)); bool fine = h.m >= FUR && h.m <= TAG; F near = 1 - smooth(60, 160, h.t);
    a = a * (1 + (r - .5f) * (h.m == CLOUD || h.m == SNOW ? .03f : fine ? .08f : .20f)); if (e < .05f && h.m != WATER && h.m != CLOUD && h.m != FALL) a = a * (1 - (h.m == INK ? -.8f : fine ? .20f : .14f) * near);
    if (b == 0 && first) *first = a * T + V{fog, fog, fog} * .2f; if (b == 0 && depth) *depth = h.t;
    L = L + T * emit[h.m] * (spec ? 1.f : .25f);
    if (h.m == WATER && h.n.y > .5f) { F c = max(0.f, -d.y), fr = .03f + .97f * powf(1 - c, 5.f); V n = norm({(vnoise(h.p.x * .35f, h.p.z * 1.1f, 900) - .5f) * .09f, 1, (vnoise(h.p.x * .35f + 40, h.p.z * 1.1f, 901) - .5f) * .09f});
      if (U(rg) < .25f + .75f * fr) { d = d - n * (2 * dot(d, n)); d.y = max(d.y, .01f); d = norm(d); o = h.p + V{0, 1e-3f, 0}; T = T * V{.86, .90, .97} * ((fr) / (.25f + .75f * fr) * 1.0f + .12f); spec = true; continue; } T = T * ((1 - fr) / (.75f * (1 - fr))); }
    T = T * a; V p = h.p + h.n * 1e-3f; spec = false;
    // The sun, soft.
    V sd = norm(SUN + V{U(rg) - .5f, U(rg) - .5f, U(rg) - .5f} * .07f); F cs = dot(h.n, sd); V sunc = V{1.0, .60, .30} * 3.6f; Hit s;
    if (h.m == CLOUD) { L = L + T * (sunc * (.30f + .45f * max(0.f, cs)) + V{.30, .20, .36} * .8f); break; }
    if (cs > 0 && !cast(p, sd, s, 1e9f, true)) L = L + T * sunc * cs;
    // One lamp of those that matter here.
    F all = 0; static thread_local vector<F> wgt; wgt.assign(lights.size(), 0); for (size_t i = 0; i < lights.size(); i++) { V to = lights[i].p - p; F d2 = dot(to, to); if (d2 > 3000) continue; F c = dot(to, h.n); if (c <= 0) continue; wgt[i] = c / sqrtf(d2) / (d2 + 2); all += wgt[i]; }
    if (all > 1e-7f) { F pick = U(rg) * all; size_t i = 0; while (i + 1 < lights.size() && pick >= wgt[i]) pick -= wgt[i], i++; V to = lights[i].p - p; F len = sqrtf(dot(to, to)); if (!cast(p, to * (1 / len), s, max(0.f, len - 1.2f), true)) L = L + T * lights[i].c * all * .32f; }
    if (b > 1) { F q = max(.05f, min(.95f, max(T.x, max(T.y, T.z)))); if (U(rg) > q) break; T = T * (1 / q); }
    F r1 = 6.2831853f * U(rg), r2 = U(rg), rs = sqrtf(r2); V w = h.n, uu = norm(cross(fabsf(w.x) > .1f ? V{0, 1, 0} : V{1, 0, 0}, w)), vv = cross(w, uu); d = norm(uu * (cosf(r1) * rs) + vv * (sinf(r1) * rs) + w * sqrtf(1 - r2)); o = p; }
  return L;
}
static V clampv(V c, F m) { F k = max(c.x, max(c.y, c.z)); return k > m ? c * (m / k) : c; }
template <class D> static void picture(int W, int H, int spp, D dir, int seed, vector<V> &col) {
  col.assign(W * H, {0, 0, 0}); vector<V> al(W * H); vector<F> dep(W * H); int n = max(1u, thread::hardware_concurrency());
  if (getenv("THREADS")) n = atoi(getenv("THREADS")); vector<thread> ts;
  for (int t = 0; t < n; t++) ts.emplace_back([&, t] { for (int y = t; y < H; y += n) { mt19937 rg(seed * 7919 + y); uniform_real_distribution<F> U(0, 1); for (int x = 0; x < W; x++) { V c = {0, 0, 0}, a = {0, 0, 0}; F de = 0; int q = max(1, (int)sqrtf(spp)); int N = q * q;
      for (int s = 0; s < N; s++) { V d = norm(dir((x + (s % q + U(rg)) / q) / W * 2 - 1, (y + (s / q + U(rg)) / q) / H * 2 - 1)), f = {0, 0, 0}; F z = 0; c = c + clampv(trace(EYE, d, rg, &f, &z), 14); a = a + f; de += z; } col[y * W + x] = c * (1.f / N); al[y * W + x] = a * (1.f / N); dep[y * W + x] = de / N; } } });
  for (auto &t : ts) t.join();
  // À-trous over the light alone: colour divided by the first surface's.
  auto lum = [](V c) { return .3f * c.x + .6f * c.y + .1f * c.z; };
  vector<V> in(W * H), o(W * H); for (int i = 0; i < W * H; i++) { V a = al[i] + V{.02f, .02f, .02f}; in[i] = dep[i] > 0 ? V{col[i].x / a.x, col[i].y / a.y, col[i].z / a.z} : col[i]; }
  for (int step = 1; step <= 4; step *= 2) { for (int y = 0; y < H; y++) for (int x = 0; x < W; x++) { int i = y * W + x; if (dep[i] <= 0) { o[i] = in[i]; continue; } V s = {0, 0, 0}; F w = 0; F li = lum(in[i]); for (int b = -2; b <= 2; b++) for (int a = -2; a <= 2; a++) { int xx = x + a * step, yy = y + b * step; if (xx < 0 || yy < 0 || xx >= W || yy >= H) continue; int j = yy * W + xx; if (dep[j] <= 0) continue; V da = al[i] - al[j]; F dz = fabsf(dep[i] - dep[j]) / (dep[i] * .004f * step + .02f), dl = (lum(in[j]) - li) / (.10f * li + .03f); F k = expf(-(a * a + b * b) * .35f - dot(da, da) * 260 - dz - dl * dl); s = s + in[j] * k; w += k; } o[i] = s * (1 / w); } in.swap(o); }
  for (int i = 0; i < W * H; i++) if (dep[i] > 0) col[i] = in[i] * (al[i] + V{.02f, .02f, .02f});
}
int main(int c, char **a) {
  mats(); build(); distances(); vector<V> all, col;
  if (!strcmp(a[1], "view")) { int W = atoi(a[2]), H = atoi(a[3]), S = atoi(a[4]); F yaw = atof(a[5]) / 57.29578f, pit = atof(a[6]) / 57.29578f, t = tanf(atof(a[7]) / 2 / 57.29578f); V f = {sinf(yaw) * cosf(pit), sinf(pit), cosf(yaw) * cosf(pit)}, r = {cosf(yaw), 0, -sinf(yaw)}, u = cross(f, r); if (u.y < 0) u = u * -1.f;
    picture(W, H, S, [&](F x, F y) { return f + r * (x * t * W / H) + u * (-y * t); }, 1, all);
    FILE *o = fopen(a[8], "wb"); fwrite(all.data(), 12, all.size(), o); fclose(o); return 0; }
  int N = atoi(a[1]), S = atoi(a[2]); for (int face = 0; face < 6; face++) { // Cube space has y down: the launcher's and the title's projection turn it over (gfx/panorama.rs).
    picture(N, N, S, [&](F u, F v) { V d; switch (face) { case 0: d = {1, -v, -u}; break; case 1: d = {-1, -v, u}; break; case 2: d = {u, 1, v}; break; case 3: d = {u, -1, -v}; break; case 4: d = {u, -v, 1}; break; default: d = {-u, -v, -1}; } return V{d.x, -d.y, d.z}; }, face + 2, col); all.insert(all.end(), col.begin(), col.end()); fprintf(stderr, "face %d\n", face); }
  FILE *o = fopen(a[3], "wb"); fwrite(all.data(), 12, all.size(), o); fclose(o);
}
