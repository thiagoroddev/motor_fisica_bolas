// Microteste de linguagem do E11 (TASK-SPIKE-011), porte em C#. Algoritmo: ../ALGORITMO.md.
// É o mesmo código que a F3 roda dentro da Unity (Mono e IL2CPP).
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Text;

static class Microteste
{
    static List<double> Numeros(string texto)
    {
        var v = new List<double>();
        var t = new StringBuilder();
        void Fechar()
        {
            if (t.Length > 0 && (char.IsAsciiDigit(t[0]) || t[0] == '-')
                && double.TryParse(t.ToString(), NumberStyles.Float, CultureInfo.InvariantCulture, out double x))
                v.Add(x);
            t.Clear();
        }
        foreach (char c in texto)
        {
            if (char.IsAsciiDigit(c) || c == '-' || c == '+' || c == '.' || c == 'e' || c == 'E') t.Append(c);
            else Fechar();
        }
        Fechar();
        return v;
    }

    static double Parede(double raio, double kParede, double hc, double d, double vn)
    {
        double pen = raio - d;
        if (pen > 0.0)
        {
            double f = kParede * Math.Sqrt(pen) * pen * (1.0 - hc * vn);
            return f < 0.0 ? 0.0 : f;
        }
        return 0.0;
    }

    static void Main(string[] args)
    {
        var v = Numeros(File.ReadAllText(args[0]));
        int n = (int)v[0];
        long passos = args.Length > 1 ? long.Parse(args[1], CultureInfo.InvariantCulture) : (long)v[1];
        double dt = v[2], raio = v[3], massa = v[4], kPar = v[5], aAm = v[6], alfa = v[7], mu = v[8], cT = v[9],
            g = v[10], kParede = v[11], meia = v[12];
        double[] x = new double[n], y = new double[n], z = new double[n];
        double[] vx = new double[n], vy = new double[n], vz = new double[n];
        double[] fx = new double[n], fy = new double[n], fz = new double[n];
        for (int i = 0; i < n; i++)
        {
            int o = 13 + 6 * i;
            x[i] = v[o]; y[i] = v[o + 1]; z[i] = v[o + 2];
            vx[i] = v[o + 3]; vy[i] = v[o + 4]; vz[i] = v[o + 5];
        }
        double diam = 2.0 * raio;
        double diam2 = diam * diam;
        double hc = 1.5 * alfa;
        double peso = -(massa * g);
        long contatos = 0;

        var relogio = Stopwatch.StartNew();
        for (long p = 0; p < passos; p++)
        {
            for (int i = 0; i < n; i++) { fx[i] = 0.0; fy[i] = peso; fz[i] = 0.0; }
            for (int i = 0; i < n; i++)
            {
                for (int j = i + 1; j < n; j++)
                {
                    double dx = x[j] - x[i];
                    double dy = y[j] - y[i];
                    double dz = z[j] - z[i];
                    double d2 = dx * dx + dy * dy + dz * dz;
                    if (d2 < diam2)
                    {
                        contatos++;
                        double dist = Math.Sqrt(d2);
                        double nx = dx / dist, ny = dy / dist, nz = dz / dist;
                        double delta = diam - dist;
                        double s = Math.Min(aAm * delta, 0.65);
                        double pf = 1.0 + 1.6 * s + 4.5 * s * s;
                        double fel = kPar * Math.Sqrt(delta) * delta * pf;
                        double rx = vx[j] - vx[i];
                        double ry = vy[j] - vy[i];
                        double rz = vz[j] - vz[i];
                        double vn = rx * nx + ry * ny + rz * nz;
                        double fn = fel * (1.0 - hc * vn);
                        if (fn < 0.0) fn = 0.0;
                        double tx = rx - nx * vn;
                        double ty = ry - ny * vn;
                        double tz = rz - nz * vn;
                        double vt = Math.Sqrt(tx * tx + ty * ty + tz * tz);
                        double ftx = 0.0, fty = 0.0, ftz = 0.0;
                        if (vt > 1e-12)
                        {
                            double e = Math.Min(mu * fn, cT * vt) / vt;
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
            for (int i = 0; i < n; i++)
            {
                fy[i] += Parede(raio, kParede, hc, y[i], vy[i]);
                fx[i] += Parede(raio, kParede, hc, x[i] + meia, vx[i]);
                fx[i] -= Parede(raio, kParede, hc, meia - x[i], -vx[i]);
                fz[i] += Parede(raio, kParede, hc, z[i] + meia, vz[i]);
                fz[i] -= Parede(raio, kParede, hc, meia - z[i], -vz[i]);
            }
            for (int i = 0; i < n; i++)
            {
                vx[i] = vx[i] + fx[i] / massa * dt;
                vy[i] = vy[i] + fy[i] / massa * dt;
                vz[i] = vz[i] + fz[i] / massa * dt;
                x[i] = x[i] + vx[i] * dt;
                y[i] = y[i] + vy[i] * dt;
                z[i] = z[i] + vz[i] * dt;
            }
        }
        double tempo = relogio.Elapsed.TotalSeconds;

        double soma = 0.0;
        for (int i = 0; i < n; i++) { soma += x[i]; soma += y[i]; soma += z[i]; soma += vx[i]; soma += vy[i]; soma += vz[i]; }
        double pares = (double)(passos * n * (n - 1) / 2);
        Console.WriteLine(string.Format(CultureInfo.InvariantCulture,
            "linguagem=csharp passos={0} bits={1:x16} soma={2:E16} contatos={3} tempo_s={4:F6} ns_por_par={5:F3}",
            passos, BitConverter.DoubleToInt64Bits(soma), soma, contatos, tempo, tempo * 1e9 / pares));
    }
}
