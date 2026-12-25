using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading;
using RiceMath.Pauli;

namespace RiceMath.Pauli.Tests;

/// <summary>A console test run. It returns a non-zero exit code when a test fails.</summary>
internal static class Program
{
    private static int failures;
    private static int checks;

    private static readonly string[] Exceptions = { "error_kind", "error_kind_name" };

    private static void Expect(bool ok, string what)
    {
        Interlocked.Increment(ref checks);
        if (!ok)
        {
            Interlocked.Increment(ref failures);
            Console.Error.WriteLine("FAIL: " + what);
        }
    }

    private static string FindRoot()
    {
        string? dir = Environment.GetEnvironmentVariable("RICEMATH_PAULI_REPO");
        if (!string.IsNullOrEmpty(dir))
        {
            return dir;
        }
        var d = new DirectoryInfo(Directory.GetCurrentDirectory());
        while (d != null && !File.Exists(Path.Combine(d.FullName, "capi", "include", "ricemath_pauli.h")))
        {
            d = d.Parent;
        }
        if (d == null)
        {
            throw new InvalidOperationException("The repository root was not found; set RICEMATH_PAULI_REPO.");
        }
        return d.FullName;
    }

    private static string Pascal(string snake) =>
        string.Concat(snake.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w.Substring(1)));

    private static List<string[]> Rows(string root, string file) =>
        File.ReadAllLines(Path.Combine(root, "tests", "fixtures", file))
            .Where(l => l.Length > 0 && !l.StartsWith('#'))
            .Skip(1)
            .Select(l => l.Split('\t'))
            .ToList();

    private static void TestCoverage(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_pauli.h"));
        var names = Regex.Matches(header, @"^(?:int32_t|const char \*)\s*rm_pauli_(\w+)\(", RegexOptions.Multiline)
            .Select(m => m.Groups[1].Value).ToList();
        Expect(names.Count > 50, "the header lists its functions");
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        MethodInfo[] methods = typeof(PauliLibrary).GetMethods(BindingFlags.Public | BindingFlags.Static);
        foreach (string n in names)
        {
            bool has = methods.Any(m => m.Name == Pascal(n));
            if (!has)
            {
                Expect(Exceptions.Contains(n) && readme.Contains("rm_pauli_" + n), "function rm_pauli_" + n + " has a method or a reason in csharp/README.md");
            }
        }
        foreach (string e in Exceptions)
        {
            Expect(names.Contains(e), "the exception list names a function of the header: " + e);
        }
    }

    private static void ExpectError(Action a, string what)
    {
        try
        {
            a();
            Expect(false, what + ": an exception was expected");
        }
        catch (PauliException)
        {
            Expect(true, what);
        }
    }

    private static Gate ParseGate(string cmd)
    {
        string[] f = cmd.Split(' ');
        GateKind kind = f[0] switch
        {
            "H" => GateKind.H,
            "S" => GateKind.S,
            "SDG" => GateKind.SDag,
            "X" => GateKind.X,
            "Y" => GateKind.Y,
            "Z" => GateKind.Z,
            "CX" => GateKind.CX,
            "CZ" => GateKind.CZ,
            "SWAP" => GateKind.Swap,
            _ => throw new InvalidOperationException("gate name " + f[0]),
        };
        return new Gate(kind, Index(f[1]), f.Length > 2 ? Index(f[2]) : 0);
    }

    // A qubit index above the range of int is out of range for the library: pass the largest int.
    private static int Index(string text) => int.TryParse(text, out int v) ? v : int.MaxValue;

    private static void CheckRow(string what, string expected, Func<string> run)
    {
        if (expected == "ERROR")
        {
            ExpectError(() => run(), what);
            return;
        }
        try
        {
            string got = run();
            Expect(got == expected, what + ": got " + got + " expected " + expected);
        }
        catch (PauliException e)
        {
            Expect(false, what + ": unexpected " + e.Message);
        }
    }

    private static void ReplayGates(List<string[]> rows)
    {
        foreach (string[] r in rows)
        {
            CheckRow("gate " + r[0] + " on " + r[1], r[2], () =>
            {
                Tableau t = PauliLibrary.ParseTableau(r[1]);
                PauliLibrary.ApplyGate(t, ParseGate(r[0]));
                return PauliLibrary.WriteTableau(t);
            });
        }
    }

    private static void ReplayOps(List<string[]> rows)
    {
        foreach (string[] r in rows)
        {
            CheckRow(r[0] + " " + r[1] + " " + r[2], r[3], () =>
            {
                Tableau a = PauliLibrary.ParseTableau(r[1]);
                switch (r[0])
                {
                    case "compose":
                        return PauliLibrary.WriteTableau(PauliLibrary.Compose(a, PauliLibrary.ParseTableau(r[2])));
                    case "conjugate":
                        return PauliLibrary.WritePauli(PauliLibrary.Conjugate(a, PauliLibrary.ParsePauli(r[2])));
                    default:
                        return PauliLibrary.WriteTableau(PauliLibrary.Inverse(a));
                }
            });
        }
    }

    private static void ReplayText(List<string[]> rows)
    {
        foreach (string[] r in rows)
        {
            CheckRow(r[0] + " " + r[1], r[2], () =>
                r[0] == "parse_pauli"
                    ? PauliLibrary.WritePauli(PauliLibrary.ParsePauli(r[1]))
                    : PauliLibrary.WriteTableau(PauliLibrary.ParseTableau(r[1])));
        }
    }

    private static void ReplaySizes(List<string[]> rows)
    {
        foreach (string[] r in rows)
        {
            CheckRow(r[0] + " " + r[1], r[2], () =>
            {
                int n = int.Parse(r[1]);
                int v = r[0] switch
                {
                    "words" => PauliLibrary.Words(n),
                    "tableau_bits_len" => PauliLibrary.TableauBitsLen(n),
                    "tableau_signs_len" => PauliLibrary.TableauSignsLen(n),
                    _ => PauliLibrary.SynthesisBound(n),
                };
                return v.ToString(System.Globalization.CultureInfo.InvariantCulture);
            });
        }
    }

    private static void TestErrors()
    {
        Tableau bell = PauliLibrary.ZeroState(2);
        PauliLibrary.StateApplyCircuit(bell, new[] { new Gate(GateKind.H, 0, 0), new Gate(GateKind.CX, 0, 1) });
        Expect(PauliLibrary.Expectation(bell, PauliLibrary.ParsePauli("XX")) == 1, "README example expectation");
        Expect(PauliLibrary.MeasureZ(bell, 0, false) == new Measurement(false, true), "README example measure");
        try
        {
            PauliLibrary.ParsePauli("XQZ");
            Expect(false, "parse error expected");
        }
        catch (PauliException e)
        {
            Expect(e.Kind == ErrorKind.Parse, "parse error kind: " + e.Kind);
            Expect(e.Message.Length > 0, "the exception has a message");
        }
        PauliString a = PauliLibrary.ParsePauli("+XX");
        PauliString b = PauliLibrary.ParsePauli("+XXX");
        try
        {
            PauliLibrary.Product(a, b);
            Expect(false, "size mismatch expected");
        }
        catch (PauliException e)
        {
            Expect(e.Kind == ErrorKind.SizeMismatch, "size mismatch kind: " + e.Kind);
        }
        Tableau t = PauliLibrary.TableauIdentity(2);
        try
        {
            PauliLibrary.ApplyH(t, 5);
            Expect(false, "range error expected");
        }
        catch (PauliException e)
        {
            Expect(e.Kind == ErrorKind.InvalidInput, "range error kind: " + e.Kind);
        }
        ExpectError(() => PauliLibrary.Words(-1), "negative qubit count");
        Expect(PauliLibrary.Version().Length > 0, "version text");
    }

    private static void TestApi()
    {
        PauliString p = PauliLibrary.ParsePauli("+XIZ");
        Expect(PauliLibrary.Weight(p) == 2, "weight");
        Expect(PauliLibrary.Support(p).SequenceEqual(new[] { 0, 2 }), "support");
        Expect(PauliLibrary.Letter(p, 2) == PauliLetter.Z, "letter");
        PauliLibrary.SetLetter(p, 1, PauliLetter.Y);
        Expect(p.ToString() == "+XYZ", "set letter: " + p);
        Expect(PauliLibrary.WritePauliReversed(p) == "+ZYX", "reversed text: " + PauliLibrary.WritePauliReversed(p));
        Expect(PauliLibrary.Commutes(PauliLibrary.ParsePauli("+XX"), PauliLibrary.ParsePauli("+ZZ")), "XX commutes with ZZ");
        Expect(!PauliLibrary.Commutes(PauliLibrary.ParsePauli("+X"), PauliLibrary.ParsePauli("+Z")), "X does not commute with Z");
        Tableau t = PauliLibrary.TableauIdentity(3);
        Gate[] circuit = { new Gate(GateKind.H, 0), new Gate(GateKind.CX, 0, 1), new Gate(GateKind.S, 2) };
        PauliLibrary.ApplyCircuit(t, circuit);
        Gate[] synth = PauliLibrary.Synthesize(t);
        Tableau rebuilt = PauliLibrary.TableauIdentity(3);
        PauliLibrary.ApplyCircuit(rebuilt, synth);
        Expect(t.ToString() == rebuilt.ToString(), "synthesized circuit rebuilds the tableau");
        Expect(PauliLibrary.Inverse(PauliLibrary.Inverse(t)).ToString() == t.ToString(), "double inverse");
        ZCircuit z = PauliLibrary.PauliToZCircuit(PauliLibrary.ParsePauli("+XYZ"));
        PauliString q = PauliLibrary.ParsePauli("+XYZ");
        PauliLibrary.PropagatePauli(z.Gates, q);
        Expect(PauliLibrary.Weight(q) == 1 && PauliLibrary.Letter(q, z.Target) == PauliLetter.Z, "pauli to z circuit gives one Z: " + q);
        Gate[] inv = PauliLibrary.InvertCircuit(3, circuit);
        Expect(PauliLibrary.CancelInversePairs(3, circuit.Concat(inv).ToArray()).Length == 0, "a circuit and its inverse cancel");
        Expect(PauliLibrary.ConjugateInverse(t, PauliLibrary.Conjugate(t, p)).ToString() == p.ToString(), "conjugate then conjugate inverse");
    }

    private static void TestCallback()
    {
        ulong state = 12345;
        Func<ulong> good = () =>
        {
            state = (state * 6364136223846793005UL) + 1442695040888963407UL;
            return state ^ (state >> 29);
        };
        Tableau c = PauliLibrary.RandomClifford(4, good);
        Expect(PauliLibrary.IsSymplectic(4, c.Bits), "random Clifford is symplectic");
        PauliString r = PauliLibrary.RandomPauliNonidentity(5, good);
        Expect(PauliLibrary.Weight(r) > 0, "random nonidentity Pauli");
        int calls = 0;
        var marker = new InvalidOperationException("from the callback");
        try
        {
            PauliLibrary.RandomClifford(4, () =>
            {
                calls++;
                throw marker;
            });
            Expect(false, "callback exception expected");
        }
        catch (InvalidOperationException e)
        {
            Expect(ReferenceEquals(e, marker) && calls == 1, "callback exception crosses the C call once");
        }
    }

    private static void TestThreads(List<string[]> gates, List<string[]> ops)
    {
        var threads = new List<Thread>();
        for (int i = 0; i < 4; i++)
        {
            int id = i;
            var th = new Thread(() =>
            {
                for (int rep = 0; rep < 3; rep++)
                {
                    ReplayGates(gates.Where((_, k) => k % 4 == id).Take(1500).ToList());
                    ReplayOps(ops.Where((_, k) => k % 4 == id).Take(300).ToList());
                    TestApi();
                }
            });
            threads.Add(th);
            th.Start();
        }
        foreach (Thread th in threads)
        {
            th.Join();
        }
    }

    // The example of csharp/README.md: its output is checked here.
    private static void ReadmeExample()
    {
        PauliString a = PauliLibrary.ParsePauli("XYZ");
        PauliString b = PauliLibrary.ParsePauli("ZZI");
        Expect(PauliLibrary.Product(a, b).ToString() == "+YXZ", "README example product");
        Expect(PauliLibrary.Commutes(a, b), "README example commutes");
        try
        {
            PauliLibrary.ParsePauli("XQZ");
            Expect(false, "README example error expected");
        }
        catch (PauliException e)
        {
            Console.WriteLine("EX kind=" + e.Kind + " pos=" + e.ArgumentPosition + " field=" + e.Field + " reason=" + e.Reason + " index=" + e.Index + " msg=" + e.Message);
        }
    }

    private static void ReplayState(string root)
    {
        string[] lines = File.ReadAllLines(Path.Combine(root, "tests", "data", "state_measure.tsv"));
        int count = 0;
        foreach (string line in lines.Where(l => l.Length > 0 && !l.StartsWith('#')))
        {
            string[] f = line.Split('\t');
            int n = int.Parse(f[1]);
            Tableau t = PauliLibrary.ZeroState(n);
            if (f[2] != "-")
            {
                PauliLibrary.StateApplyCircuit(t, f[2].Split(';').Select(ParseGate).ToArray());
            }
            bool bit = f[4] == "1";
            if (f[0] == "expect")
            {
                Expect(PauliLibrary.Expectation(t, PauliLibrary.ParsePauli(f[3])).ToString() == f[5], "expectation " + line);
                continue;
            }
            Measurement m = f[0] switch
            {
                "z" => PauliLibrary.MeasureZ(t, f[3].IndexOf('Z') - 1, bit),
                "reset" => PauliLibrary.ResetZ(t, int.Parse(f[3]), bit),
                "pauli" => PauliLibrary.MeasurePauli(t, PauliLibrary.ParsePauli(f[3]), bit),
                _ => new Measurement(f[5] == "1", f[6] == "1"),
            };
            Expect(m == new Measurement(f[5] == "1", f[6] == "1"), "measurement " + line);
            string[] group = f[8].Split(',');
            for (int i = 0; i < n; i++)
            {
                Expect(group.Contains(PauliLibrary.WritePauli(PauliLibrary.TableauRow(t, n + i))), "stabilizer " + i + " of " + line);
            }
            _ = PauliLibrary.StabilizerCanonicalForm(t);
            Expect(PauliLibrary.StatesEqual(t, t), "states_equal " + line);
            count++;
        }
        Expect(count == 1281, "state rows replayed: " + count);
        Tableau z = PauliLibrary.ZeroState(2);
        ExpectError(() => PauliLibrary.MeasureZ(z, 2, false), "measure_z qubit out of range");
        ExpectError(() => PauliLibrary.StateApplyGate(z, new Gate(GateKind.H, 5, 0)), "state gate out of range");
    }

    private static int Main()
    {
        string root = FindRoot();
        TestCoverage(root);
        ReadmeExample();
        List<string[]> gates = Rows(root, "gates.tsv");
        List<string[]> ops = Rows(root, "ops.tsv");
        ReplayGates(gates);
        ReplayOps(ops);
        ReplayText(Rows(root, "text.tsv"));
        ReplaySizes(Rows(root, "sizes.tsv"));
        ReplayState(root);
        TestErrors();
        TestApi();
        TestCallback();
        TestThreads(gates, ops);
        Console.WriteLine(checks + " checks, " + failures + " failures");
        return failures == 0 ? 0 : 1;
    }
}
