// Microteste de linguagem do E11 (TASK-SPIKE-011), porte em C++. Algoritmo: ../ALGORITMO.md.
// g++ -O2 -std=c++17 -ffp-contract=off microteste.cpp -o microteste_cpp
#include <chrono>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <sstream>
#include <string>
#include <vector>

static std::vector<double> numeros(const std::string &texto) {
  std::vector<double> v;
  std::string t;
  auto fechar = [&]() {
    if (!t.empty() && (std::isdigit(static_cast<unsigned char>(t[0])) || t[0] == '-')) {
      char *fim = nullptr;
      double x = std::strtod(t.c_str(), &fim);
      if (fim != t.c_str() && *fim == '\0') v.push_back(x);  // como o parse do Rust: só o número inteiro
    }
    t.clear();
  };
  for (char c : texto) {
    if (std::isdigit(static_cast<unsigned char>(c)) || c == '-' || c == '+' || c == '.' || c == 'e' || c == 'E') t += c;
    else fechar();
  }
  fechar();
  return v;
}

static double parede(double raio, double k_parede, double hc, double d, double vn) {
  double pen = raio - d;
  if (pen > 0.0) {
    double f = k_parede * std::sqrt(pen) * pen * (1.0 - hc * vn);
    return f < 0.0 ? 0.0 : f;
  }
  return 0.0;
}

int main(int argc, char **argv) {
  std::ifstream arquivo(argv[1]);
  std::stringstream ss;
  ss << arquivo.rdbuf();
  std::vector<double> v = numeros(ss.str());
  const size_t n = static_cast<size_t>(v[0]);
  const size_t passos = argc > 2 ? std::strtoull(argv[2], nullptr, 10) : static_cast<size_t>(v[1]);
  const double dt = v[2], raio = v[3], massa = v[4], k_par = v[5], a_am = v[6], alfa = v[7], mu = v[8], c_t = v[9],
               g = v[10], k_parede = v[11], meia = v[12];
  const double *b = v.data() + 13;
  std::vector<double> x(n), y(n), z(n), vx(n), vy(n), vz(n), fx(n), fy(n), fz(n);
  for (size_t i = 0; i < n; i++) {
    x[i] = b[6 * i]; y[i] = b[6 * i + 1]; z[i] = b[6 * i + 2];
    vx[i] = b[6 * i + 3]; vy[i] = b[6 * i + 4]; vz[i] = b[6 * i + 5];
  }
  const double diam = 2.0 * raio;
  const double diam2 = diam * diam;
  const double hc = 1.5 * alfa;
  const double peso = -(massa * g);
  uint64_t contatos = 0;

  auto inicio = std::chrono::steady_clock::now();
  for (size_t p = 0; p < passos; p++) {
    for (size_t i = 0; i < n; i++) { fx[i] = 0.0; fy[i] = peso; fz[i] = 0.0; }
    for (size_t i = 0; i < n; i++) {
      for (size_t j = i + 1; j < n; j++) {
        double dx = x[j] - x[i];
        double dy = y[j] - y[i];
        double dz = z[j] - z[i];
        double d2 = dx * dx + dy * dy + dz * dz;
        if (d2 < diam2) {
          contatos++;
          double dist = std::sqrt(d2);
          double nx = dx / dist, ny = dy / dist, nz = dz / dist;
          double delta = diam - dist;
          double s = std::fmin(a_am * delta, 0.65);
          double pf = 1.0 + 1.6 * s + 4.5 * s * s;
          double fel = k_par * std::sqrt(delta) * delta * pf;
          double rx = vx[j] - vx[i];
          double ry = vy[j] - vy[i];
          double rz = vz[j] - vz[i];
          double vn = rx * nx + ry * ny + rz * nz;
          double fn = fel * (1.0 - hc * vn);
          if (fn < 0.0) fn = 0.0;
          double tx = rx - nx * vn;
          double ty = ry - ny * vn;
          double tz = rz - nz * vn;
          double vt = std::sqrt(tx * tx + ty * ty + tz * tz);
          double ftx = 0.0, fty = 0.0, ftz = 0.0;
          if (vt > 1e-12) {
            double e = std::fmin(mu * fn, c_t * vt) / vt;
            ftx = tx * e; fty = ty * e; ftz = tz * e;
          }
          double gx = ftx - nx * fn;
          double gy = fty - ny * fn;
          double gz = ftz - nz * fn;
          fx[i] += gx; fy[i] += gy; fz[i] += gz;
          fx[j] -= gx; fy[j] -= gy; fz[j] -= gz;
        }
      }
    }
    for (size_t i = 0; i < n; i++) {
      fy[i] += parede(raio, k_parede, hc, y[i], vy[i]);
      fx[i] += parede(raio, k_parede, hc, x[i] + meia, vx[i]);
      fx[i] -= parede(raio, k_parede, hc, meia - x[i], -vx[i]);
      fz[i] += parede(raio, k_parede, hc, z[i] + meia, vz[i]);
      fz[i] -= parede(raio, k_parede, hc, meia - z[i], -vz[i]);
    }
    for (size_t i = 0; i < n; i++) {
      vx[i] = vx[i] + fx[i] / massa * dt;
      vy[i] = vy[i] + fy[i] / massa * dt;
      vz[i] = vz[i] + fz[i] / massa * dt;
      x[i] = x[i] + vx[i] * dt;
      y[i] = y[i] + vy[i] * dt;
      z[i] = z[i] + vz[i] * dt;
    }
  }
  double tempo = std::chrono::duration<double>(std::chrono::steady_clock::now() - inicio).count();

  double soma = 0.0;
  for (size_t i = 0; i < n; i++) { soma += x[i]; soma += y[i]; soma += z[i]; soma += vx[i]; soma += vy[i]; soma += vz[i]; }
  uint64_t bits;
  std::memcpy(&bits, &soma, sizeof bits);
  double pares = static_cast<double>(passos * n * (n - 1) / 2);
  std::printf("linguagem=cpp passos=%zu bits=%016llx soma=%.17e contatos=%llu tempo_s=%.6f ns_por_par=%.3f\n", passos,
              static_cast<unsigned long long>(bits), soma, static_cast<unsigned long long>(contatos), tempo,
              tempo * 1e9 / pares);
  return 0;
}
