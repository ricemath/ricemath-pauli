using System;
using System.Runtime.CompilerServices;
using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Pauli;

/// <summary>Pins a managed Pauli string so that the C library can read and write it.</summary>
internal sealed unsafe class PinS : IDisposable
{
    private GCHandle hx;
    private GCHandle hz;
    private readonly PauliString source;

    internal PinS(PauliString s)
    {
        source = s;
        hx = GCHandle.Alloc(s.X, GCHandleType.Pinned);
        hz = GCHandle.Alloc(s.Z, GCHandleType.Pinned);
        P = (NStr*)NativeMemory.Alloc((nuint)sizeof(NStr));
        P->N = PauliLibrary.U(s.N);
        P->X = (ulong*)hx.AddrOfPinnedObject();
        P->Z = (ulong*)hz.AddrOfPinnedObject();
        P->Phase = s.Phase;
    }

    internal NStr* P { get; private set; }

    /// <summary>Copy the size and phase written by the library back to the managed string.</summary>
    internal void ReadBack()
    {
        source.N = (int)P->N;
        source.Phase = P->Phase;
    }

    public void Dispose()
    {
        if (P != null)
        {
            NativeMemory.Free(P);
            P = null;
            hx.Free();
            hz.Free();
        }
    }
}

/// <summary>Pins a managed tableau so that the C library can read and write it.</summary>
internal sealed unsafe class PinT : IDisposable
{
    private GCHandle hb;
    private GCHandle hs;
    private readonly Tableau source;

    internal PinT(Tableau t)
    {
        source = t;
        hb = GCHandle.Alloc(t.Bits, GCHandleType.Pinned);
        hs = GCHandle.Alloc(t.Signs, GCHandleType.Pinned);
        P = (NTab*)NativeMemory.Alloc((nuint)sizeof(NTab));
        P->N = PauliLibrary.U(t.N);
        P->Bits = (ulong*)hb.AddrOfPinnedObject();
        P->Signs = (ulong*)hs.AddrOfPinnedObject();
    }

    internal NTab* P { get; private set; }

    internal void ReadBack()
    {
        source.N = (int)P->N;
    }

    public void Dispose()
    {
        if (P != null)
        {
            NativeMemory.Free(P);
            P = null;
            hb.Free();
            hs.Free();
        }
    }
}

internal sealed class RngState
{
    internal Func<ulong> Source = () => 0;
    internal Exception? Error;
    internal ulong Fallback = 0x9E3779B97F4A7C15UL;
}

/// <summary>The functions of the library. Every method throws <see cref="PauliException"/> when the C library rejects its input.</summary>
public static unsafe class PauliLibrary
{
    private const int MaxQubits = 16384;

    internal static nuint U(int v) => v < 0 ? nuint.MaxValue : (nuint)v;

    private static ErrorKind KindOf(int code)
    {
        int k = code & 0xFF;
        return k >= 1 && k <= 8 ? (ErrorKind)k : ErrorKind.UnknownError;
    }

    private static string Text(byte* p, int max)
    {
        int n = 0;
        while (n < max && p[n] != 0)
        {
            n++;
        }
        return Encoding.UTF8.GetString(p, n);
    }

    private static void Check(int code, NDetail* d)
    {
        if (code == 0)
        {
            return;
        }
        ErrorKind kind = KindOf(code);
        int pos = code >> 8;
        string field = Text(d->Field, 32);
        string reason = Text(d->Reason, 128);
        string msg = kind + (reason.Length > 0 ? ": " + reason : string.Empty) + (field.Length > 0 ? " (" + field + ")" : string.Empty);
        throw new PauliException(kind, msg)
        {
            ArgumentPosition = pos > 0 ? pos - 1 : null,
            Field = field,
            Reason = reason,
            Expected = (d->Set & 1) != 0 ? d->Expected : null,
            Found = (d->Set & 2) != 0 ? d->Found : null,
            Index = (d->Set & 4) != 0 ? d->Index : null,
            ExpectedValue = (d->Set & 8) != 0 ? d->ExpectedValue : null,
            FoundValue = (d->Set & 16) != 0 ? d->FoundValue : null,
        };
    }

    private static int Size(delegate*<nuint, nuint*, NDetail*, int> f, int n)
    {
        if (n < 0)
        {
            throw new PauliException(ErrorKind.InvalidInput, "the number of qubits is negative");
        }

        nuint o = 0;
        NDetail d = default;
        Check(f(U(n), &o, &d), &d);
        return (int)o;
    }

    private static NGate[] ToNative(ReadOnlySpan<Gate> gates, int extra = 0)
    {
        var r = new NGate[Math.Max(1, gates.Length + extra)];
        for (int i = 0; i < gates.Length; i++)
        {
            r[i] = new NGate { Kind = (int)gates[i].Kind, A = U(gates[i].A), B = U(gates[i].B) };
        }
        return r;
    }

    private static Gate[] FromNative(NGate[] g, int count)
    {
        var r = new Gate[count];
        for (int i = 0; i < count; i++)
        {
            r[i] = new Gate((GateKind)g[i].Kind, (int)g[i].A, (int)g[i].B);
        }
        return r;
    }

    private static PauliString NewString(int n)
    {
        int w = n < 0 ? 0 : Words(n);
        return new PauliString(n, new ulong[w], new ulong[w], 0);
    }

    private static Tableau NewTableau(int n)
    {
        return new Tableau(n, new ulong[TableauBitsLen(n)], new ulong[TableauSignsLen(n)]);
    }

    /// <summary>The version of the C library.</summary>
    public static string Version() => Marshal.PtrToStringUTF8(Native.rm_pauli_version()) ?? string.Empty;

    /// <summary>The number of 64-bit words of one row of n qubits.</summary>
    public static int Words(int n) => Size(&Native.rm_pauli_words, n);

    /// <summary>The number of bit words of a tableau of n qubits.</summary>
    public static int TableauBitsLen(int n) => Size(&Native.rm_pauli_tableau_bits_len, n);

    /// <summary>The number of sign words of a tableau of n qubits.</summary>
    public static int TableauSignsLen(int n) => Size(&Native.rm_pauli_tableau_signs_len, n);

    /// <summary>The largest number of gates that <see cref="Synthesize"/> can write for n qubits.</summary>
    public static int SynthesisBound(int n) => Size(&Native.rm_pauli_synthesis_bound, n);

    /// <summary>The largest number of gates of <see cref="PauliToZCircuit"/> for n qubits.</summary>
    public static int PauliToZBound(int n) => Size(&Native.rm_pauli_pauli_to_z_bound, n);

    /// <summary>The identity Pauli string on n qubits.</summary>
    public static PauliString Identity(int n)
    {
        PauliString p = NewString(n);
        using var ps = new PinS(p);
        NDetail d = default;
        Check(Native.rm_pauli_identity(ps.P, &d), &d);
        ps.ReadBack();
        return p;
    }

    /// <summary>The letter of qubit q.</summary>
    public static PauliLetter Letter(PauliString p, int q)
    {
        using var ps = new PinS(p);
        int o = 0;
        NDetail d = default;
        Check(Native.rm_pauli_letter(ps.P, U(q), &o, &d), &d);
        return (PauliLetter)o;
    }

    /// <summary>Set the letter of qubit q.</summary>
    public static void SetLetter(PauliString p, int q, PauliLetter letter)
    {
        using var ps = new PinS(p);
        NDetail d = default;
        Check(Native.rm_pauli_set_letter(ps.P, U(q), (int)letter, &d), &d);
        ps.ReadBack();
    }

    /// <summary>The number of qubits that carry a letter other than I.</summary>
    public static int Weight(PauliString p)
    {
        using var ps = new PinS(p);
        nuint o = 0;
        NDetail d = default;
        Check(Native.rm_pauli_weight(ps.P, &o, &d), &d);
        return (int)o;
    }

    /// <summary>The qubits that carry a letter other than I, in rising order.</summary>
    public static int[] Support(PauliString p)
    {
        int w = Weight(p);
        var buf = new nuint[Math.Max(1, w)];
        using var ps = new PinS(p);
        nuint count = 0;
        NDetail d = default;
        fixed (nuint* b = buf)
        {
            Check(Native.rm_pauli_support(ps.P, b, (nuint)buf.Length, &count, &d), &d);
        }
        var r = new int[(int)count];
        for (int i = 0; i < r.Length; i++)
        {
            r[i] = (int)buf[i];
        }
        return r;
    }

    /// <summary>The product a * b.</summary>
    public static PauliString Product(PauliString a, PauliString b)
    {
        PauliString o = NewString(a.N);
        using var pa = new PinS(a);
        using var pb = new PinS(b);
        using var po = new PinS(o);
        NDetail d = default;
        Check(Native.rm_pauli_product(pa.P, pb.P, po.P, &d), &d);
        po.ReadBack();
        return o;
    }

    /// <summary>The symplectic inner product of a and b: true when it is 1.</summary>
    public static bool SymplecticInnerProduct(PauliString a, PauliString b)
    {
        using var pa = new PinS(a);
        using var pb = new PinS(b);
        byte o = 0;
        NDetail d = default;
        Check(Native.rm_pauli_symplectic_inner_product(pa.P, pb.P, &o, &d), &d);
        return o != 0;
    }

    /// <summary>True when a and b commute.</summary>
    public static bool Commutes(PauliString a, PauliString b)
    {
        using var pa = new PinS(a);
        using var pb = new PinS(b);
        int o = 0;
        NDetail d = default;
        Check(Native.rm_pauli_commutes(pa.P, pb.P, &o, &d), &d);
        return o != 0;
    }

    private static void Apply1(delegate*<NTab*, nuint, NDetail*, int> f, Tableau t, int q)
    {
        using var pt = new PinT(t);
        NDetail d = default;
        Check(f(pt.P, U(q), &d), &d);
    }

    private static void Apply2(delegate*<NTab*, nuint, nuint, NDetail*, int> f, Tableau t, int a, int b)
    {
        using var pt = new PinT(t);
        NDetail d = default;
        Check(f(pt.P, U(a), U(b), &d), &d);
    }

    /// <summary>Apply H to qubit q.</summary>
    public static void ApplyH(Tableau t, int q) => Apply1(&Native.rm_pauli_apply_h, t, q);

    /// <summary>Apply S to qubit q.</summary>
    public static void ApplyS(Tableau t, int q) => Apply1(&Native.rm_pauli_apply_s, t, q);

    /// <summary>Apply the inverse of S to qubit q.</summary>
    public static void ApplySDag(Tableau t, int q) => Apply1(&Native.rm_pauli_apply_s_dag, t, q);

    /// <summary>Apply X to qubit q.</summary>
    public static void ApplyX(Tableau t, int q) => Apply1(&Native.rm_pauli_apply_x, t, q);

    /// <summary>Apply Y to qubit q.</summary>
    public static void ApplyY(Tableau t, int q) => Apply1(&Native.rm_pauli_apply_y, t, q);

    /// <summary>Apply Z to qubit q.</summary>
    public static void ApplyZ(Tableau t, int q) => Apply1(&Native.rm_pauli_apply_z, t, q);

    /// <summary>Apply the square root of X to qubit q.</summary>
    public static void ApplySqrtX(Tableau t, int q) => Apply1(&Native.rm_pauli_apply_sqrt_x, t, q);

    /// <summary>Apply the inverse square root of X to qubit q.</summary>
    public static void ApplySqrtXDag(Tableau t, int q) => Apply1(&Native.rm_pauli_apply_sqrt_x_dag, t, q);

    /// <summary>Apply the square root of Y to qubit q.</summary>
    public static void ApplySqrtY(Tableau t, int q) => Apply1(&Native.rm_pauli_apply_sqrt_y, t, q);

    /// <summary>Apply the inverse square root of Y to qubit q.</summary>
    public static void ApplySqrtYDag(Tableau t, int q) => Apply1(&Native.rm_pauli_apply_sqrt_y_dag, t, q);

    /// <summary>Apply a controlled X.</summary>
    public static void ApplyCx(Tableau t, int control, int target) => Apply2(&Native.rm_pauli_apply_cx, t, control, target);

    /// <summary>Apply a controlled Y.</summary>
    public static void ApplyCy(Tableau t, int control, int target) => Apply2(&Native.rm_pauli_apply_cy, t, control, target);

    /// <summary>Apply a controlled Z.</summary>
    public static void ApplyCz(Tableau t, int a, int b) => Apply2(&Native.rm_pauli_apply_cz, t, a, b);

    /// <summary>Apply a swap.</summary>
    public static void ApplySwap(Tableau t, int a, int b) => Apply2(&Native.rm_pauli_apply_swap, t, a, b);

    /// <summary>Apply an iSWAP.</summary>
    public static void ApplyIswap(Tableau t, int a, int b) => Apply2(&Native.rm_pauli_apply_iswap, t, a, b);

    /// <summary>Apply the inverse of an iSWAP.</summary>
    public static void ApplyIswapDag(Tableau t, int a, int b) => Apply2(&Native.rm_pauli_apply_iswap_dag, t, a, b);

    /// <summary>Apply the square root of XX.</summary>
    public static void ApplySqrtXx(Tableau t, int a, int b) => Apply2(&Native.rm_pauli_apply_sqrt_xx, t, a, b);

    /// <summary>Apply the inverse square root of XX.</summary>
    public static void ApplySqrtXxDag(Tableau t, int a, int b) => Apply2(&Native.rm_pauli_apply_sqrt_xx_dag, t, a, b);

    /// <summary>Apply the square root of YY.</summary>
    public static void ApplySqrtYy(Tableau t, int a, int b) => Apply2(&Native.rm_pauli_apply_sqrt_yy, t, a, b);

    /// <summary>Apply the inverse square root of YY.</summary>
    public static void ApplySqrtYyDag(Tableau t, int a, int b) => Apply2(&Native.rm_pauli_apply_sqrt_yy_dag, t, a, b);

    /// <summary>Apply the square root of ZZ.</summary>
    public static void ApplySqrtZz(Tableau t, int a, int b) => Apply2(&Native.rm_pauli_apply_sqrt_zz, t, a, b);

    /// <summary>Apply the inverse square root of ZZ.</summary>
    public static void ApplySqrtZzDag(Tableau t, int a, int b) => Apply2(&Native.rm_pauli_apply_sqrt_zz_dag, t, a, b);

    /// <summary>The identity tableau on n qubits.</summary>
    public static Tableau TableauIdentity(int n)
    {
        Tableau t = NewTableau(n);
        using var pt = new PinT(t);
        NDetail d = default;
        Check(Native.rm_pauli_tableau_identity(pt.P, &d), &d);
        pt.ReadBack();
        return t;
    }

    /// <summary>True when the bit words describe a symplectic tableau of n qubits.</summary>
    public static bool IsSymplectic(int n, ReadOnlySpan<ulong> bits)
    {
        int o = 0;
        NDetail d = default;
        fixed (ulong* b = bits)
        {
            Check(Native.rm_pauli_is_symplectic(U(n), b, (nuint)bits.Length, &o, &d), &d);
        }
        return o != 0;
    }

    /// <summary>Row r of a tableau (0 to 2N - 1) as a Pauli string.</summary>
    public static PauliString TableauRow(Tableau t, int r)
    {
        PauliString o = NewString(t.N);
        using var pt = new PinT(t);
        using var po = new PinS(o);
        NDetail d = default;
        Check(Native.rm_pauli_tableau_row(pt.P, U(r), po.P, &d), &d);
        po.ReadBack();
        return o;
    }

    /// <summary>Apply one gate.</summary>
    public static void ApplyGate(Tableau t, Gate gate)
    {
        NGate g = new NGate { Kind = (int)gate.Kind, A = U(gate.A), B = U(gate.B) };
        using var pt = new PinT(t);
        NDetail d = default;
        Check(Native.rm_pauli_apply_gate(pt.P, &g, &d), &d);
    }

    /// <summary>Apply a list of gates in order.</summary>
    public static void ApplyCircuit(Tableau t, ReadOnlySpan<Gate> gates)
    {
        NGate[] g = ToNative(gates);
        using var pt = new PinT(t);
        NDetail d = default;
        fixed (NGate* gp = g)
        {
            Check(Native.rm_pauli_apply_circuit(pt.P, gp, (nuint)gates.Length, &d), &d);
        }
    }

    /// <summary>The image of Pauli string p under the tableau t.</summary>
    public static PauliString Conjugate(Tableau t, PauliString p)
    {
        PauliString o = NewString(p.N);
        using var pt = new PinT(t);
        using var pp = new PinS(p);
        using var po = new PinS(o);
        NDetail d = default;
        Check(Native.rm_pauli_conjugate(pt.P, pp.P, po.P, &d), &d);
        po.ReadBack();
        return o;
    }

    /// <summary>The image of Pauli string p under the inverse of the tableau t.</summary>
    public static PauliString ConjugateInverse(Tableau t, PauliString p)
    {
        PauliString o = NewString(p.N);
        var work = new ulong[Math.Max(1, 2 * Words(Math.Max(t.N, 0)))];
        using var pt = new PinT(t);
        using var pp = new PinS(p);
        using var po = new PinS(o);
        NDetail d = default;
        fixed (ulong* w = work)
        {
            Check(Native.rm_pauli_conjugate_inverse(pt.P, pp.P, po.P, w, (nuint)work.Length, &d), &d);
        }
        po.ReadBack();
        return o;
    }

    /// <summary>The tableau of "first" followed by "second".</summary>
    public static Tableau Compose(Tableau first, Tableau second)
    {
        Tableau o = NewTableau(first.N);
        using var pa = new PinT(first);
        using var pb = new PinT(second);
        using var po = new PinT(o);
        NDetail d = default;
        Check(Native.rm_pauli_compose(pa.P, pb.P, po.P, &d), &d);
        po.ReadBack();
        return o;
    }

    /// <summary>The inverse tableau.</summary>
    public static Tableau Inverse(Tableau t)
    {
        Tableau o = NewTableau(t.N);
        using var pt = new PinT(t);
        using var po = new PinT(o);
        NDetail d = default;
        Check(Native.rm_pauli_inverse(pt.P, po.P, &d), &d);
        po.ReadBack();
        return o;
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    private static ulong RngCallback(void* ctx)
    {
        var st = (RngState)GCHandle.FromIntPtr((IntPtr)ctx).Target!;
        if (st.Error == null)
        {
            try
            {
                return st.Source();
            }
            catch (Exception e)
            {
                st.Error = e;
            }
        }
        // After an exception the C call is still running. Feed it a fixed pseudo-random stream so that it ends soon.
        st.Fallback += 0x9E3779B97F4A7C15UL;
        ulong z = st.Fallback;
        z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9UL;
        z = (z ^ (z >> 27)) * 0x94D049BB133111EBUL;
        return z ^ (z >> 31);
    }

    private static void WithRng(Func<ulong> source, Func<IntPtr, int> call)
    {
        ArgumentNullException.ThrowIfNull(source);
        var st = new RngState { Source = source };
        GCHandle h = GCHandle.Alloc(st);
        try
        {
            Exception? failure = null;
            try
            {
                call(GCHandle.ToIntPtr(h));
            }
            catch (PauliException e) when (st.Error == null)
            {
                failure = e;
            }
            if (st.Error != null)
            {
                ExceptionDispatchInfo.Capture(st.Error).Throw();
            }
            if (failure != null)
            {
                ExceptionDispatchInfo.Capture(failure).Throw();
            }
        }
        finally
        {
            h.Free();
        }
    }

    /// <summary>A random Clifford tableau on n qubits. "source" gives 64 random bits for each call.
    /// An exception of "source" ends the call and is thrown again here.</summary>
    public static Tableau RandomClifford(int n, Func<ulong> source)
    {
        Tableau t = NewTableau(n);
        WithRng(source, ctx =>
        {
            using var pt = new PinT(t);
            NDetail d = default;
            Check(Native.rm_pauli_random_clifford(pt.P, &RngCallback, (void*)ctx, &d), &d);
            pt.ReadBack();
            return 0;
        });
        return t;
    }

    /// <summary>A random Pauli string on n qubits.</summary>
    public static PauliString RandomPauli(int n, Func<ulong> source)
    {
        PauliString p = NewString(n);
        WithRng(source, ctx =>
        {
            using var ps = new PinS(p);
            NDetail d = default;
            Check(Native.rm_pauli_random_pauli(ps.P, &RngCallback, (void*)ctx, &d), &d);
            ps.ReadBack();
            return 0;
        });
        return p;
    }

    /// <summary>A random Pauli string on n qubits that is not the identity.</summary>
    public static PauliString RandomPauliNonidentity(int n, Func<ulong> source)
    {
        PauliString p = NewString(n);
        WithRng(source, ctx =>
        {
            using var ps = new PinS(p);
            NDetail d = default;
            Check(Native.rm_pauli_random_pauli_nonidentity(ps.P, &RngCallback, (void*)ctx, &d), &d);
            ps.ReadBack();
            return 0;
        });
        return p;
    }

    /// <summary>A circuit of gates that builds the tableau t from the identity.</summary>
    public static Gate[] Synthesize(Tableau t)
    {
        int bound = SynthesisBound(t.N);
        var g = new NGate[Math.Max(1, bound)];
        Tableau work = new Tableau(t.N, new ulong[t.Bits.Length], new ulong[t.Signs.Length]);
        using var pt = new PinT(t);
        using var pw = new PinT(work);
        nuint count = 0;
        NDetail d = default;
        fixed (NGate* gp = g)
        {
            Check(Native.rm_pauli_synthesize(pt.P, pw.P, gp, (nuint)bound, &count, &d), &d);
        }
        return FromNative(g, (int)count);
    }

    private static int WordsFor(int n) => Words(Math.Min(Math.Max(n, 0), MaxQubits));

    /// <summary>Parse a Pauli string such as +XIZ.</summary>
    public static PauliString ParsePauli(string text)
    {
        ArgumentNullException.ThrowIfNull(text);
        byte[] s = Encoding.UTF8.GetBytes(text + "\0");
        int len = s.Length - 1;
        var tmp = new PauliString(0, new ulong[Math.Max(1, WordsFor(len))], new ulong[Math.Max(1, WordsFor(len))], 0);
        using var po = new PinS(tmp);
        NDetail d = default;
        fixed (byte* sp = s)
        {
            Check(Native.rm_pauli_parse_pauli(sp, (nuint)len, po.P, (nuint)tmp.X.Length, &d), &d);
        }
        po.ReadBack();
        return Trim(tmp);
    }

    /// <summary>Parse the sparse form of a Pauli string on n qubits, for example X0 Z3.</summary>
    public static PauliString ParsePauliSparse(string text, int n)
    {
        ArgumentNullException.ThrowIfNull(text);
        byte[] s = Encoding.UTF8.GetBytes(text + "\0");
        int w = WordsFor(n);
        var tmp = new PauliString(0, new ulong[Math.Max(1, w)], new ulong[Math.Max(1, w)], 0);
        using var po = new PinS(tmp);
        NDetail d = default;
        fixed (byte* sp = s)
        {
            Check(Native.rm_pauli_parse_pauli_sparse(sp, (nuint)(s.Length - 1), U(n), po.P, (nuint)tmp.X.Length, &d), &d);
        }
        po.ReadBack();
        return Trim(tmp);
    }

    /// <summary>Parse a Pauli string whose first letter is the last qubit.</summary>
    public static PauliString ParsePauliReversed(string text)
    {
        ArgumentNullException.ThrowIfNull(text);
        byte[] s = Encoding.UTF8.GetBytes(text + "\0");
        int len = s.Length - 1;
        var tmp = new PauliString(0, new ulong[Math.Max(1, WordsFor(len))], new ulong[Math.Max(1, WordsFor(len))], 0);
        using var po = new PinS(tmp);
        NDetail d = default;
        fixed (byte* sp = s)
        {
            Check(Native.rm_pauli_parse_pauli_reversed(sp, (nuint)len, po.P, (nuint)tmp.X.Length, &d), &d);
        }
        po.ReadBack();
        return Trim(tmp);
    }

    private static PauliString Trim(PauliString p)
    {
        int w = p.N > 0 ? Words(p.N) : 0;
        return new PauliString(p.N, p.X.AsSpan(0, w).ToArray(), p.Z.AsSpan(0, w).ToArray(), p.Phase);
    }

    private static string WriteStr(delegate*<NStr*, byte*, nuint, nuint*, NDetail*, int> f, PauliString p)
    {
        using var ps = new PinS(p);
        for (long cap = Math.Max(0, p.N) + 3; ; cap *= 2)
        {
            var buf = new byte[cap];
            nuint len = 0;
            NDetail d = default;
            int code;
            fixed (byte* b = buf)
            {
                code = f(ps.P, b, (nuint)cap, &len, &d);
            }
            if (code == 0)
            {
                int end = Array.IndexOf(buf, (byte)0);
                return Encoding.UTF8.GetString(buf, 0, end < 0 ? (int)len : end);
            }
            if (KindOf(code) != ErrorKind.BufferTooSmall || cap > (1L << 28))
            {
                Check(code, &d);
            }
        }
    }

    /// <summary>The text of a Pauli string, for example +XIZ.</summary>
    public static string WritePauli(PauliString p) => WriteStr(&Native.rm_pauli_write_pauli, p);

    /// <summary>The sparse text of a Pauli string.</summary>
    public static string WritePauliSparse(PauliString p) => WriteStr(&Native.rm_pauli_write_pauli_sparse, p);

    /// <summary>The text of a Pauli string with the last qubit first.</summary>
    public static string WritePauliReversed(PauliString p) => WriteStr(&Native.rm_pauli_write_pauli_reversed, p);

    /// <summary>Parse the text of a tableau: 2n Pauli texts separated by commas.</summary>
    public static Tableau ParseTableau(string text)
    {
        ArgumentNullException.ThrowIfNull(text);
        byte[] s = Encoding.UTF8.GetBytes(text + "\0");
        int fields = 1;
        foreach (char c in text)
        {
            if (c == ',')
            {
                fields++;
            }
        }
        int guess = Math.Min(fields / 2, MaxQubits);
        var tmp = new Tableau(0, new ulong[Math.Max(1, TableauBitsLen(guess))], new ulong[Math.Max(1, TableauSignsLen(guess))]);
        using var pt = new PinT(tmp);
        NDetail d = default;
        fixed (byte* sp = s)
        {
            Check(Native.rm_pauli_parse_tableau(sp, (nuint)(s.Length - 1), pt.P, (nuint)tmp.Bits.Length, (nuint)tmp.Signs.Length, &d), &d);
        }
        pt.ReadBack();
        return new Tableau(tmp.N, tmp.Bits.AsSpan(0, TableauBitsLen(tmp.N)).ToArray(), tmp.Signs.AsSpan(0, TableauSignsLen(tmp.N)).ToArray());
    }

    /// <summary>The text of a tableau.</summary>
    public static string WriteTableau(Tableau t)
    {
        long n = Math.Max(0, t.N);
        long cap = 2 * n * (n + 2) + 3;
        var buf = new byte[cap];
        using var pt = new PinT(t);
        nuint len = 0;
        NDetail d = default;
        fixed (byte* b = buf)
        {
            Check(Native.rm_pauli_write_tableau(pt.P, b, (nuint)cap, &len, &d), &d);
        }
        int end = Array.IndexOf(buf, (byte)0);
        return Encoding.UTF8.GetString(buf, 0, end < 0 ? (int)len : end);
    }

    /// <summary>The inverse circuit of a gate list on n qubits.</summary>
    public static Gate[] InvertCircuit(int n, ReadOnlySpan<Gate> gates)
    {
        NGate[] g = ToNative(gates);
        NGate[] o = ToNative(gates);
        NDetail d = default;
        fixed (NGate* gp = g)
        fixed (NGate* op = o)
        {
            Check(Native.rm_pauli_invert_circuit(U(n), gp, (nuint)gates.Length, op, (nuint)gates.Length, &d), &d);
        }
        return FromNative(o, gates.Length);
    }

    /// <summary>Remove adjacent gates that undo each other. Returns the shorter list.</summary>
    public static Gate[] CancelInversePairs(int n, ReadOnlySpan<Gate> gates)
    {
        NGate[] g = ToNative(gates);
        nuint count = 0;
        NDetail d = default;
        fixed (NGate* gp = g)
        {
            Check(Native.rm_pauli_cancel_inverse_pairs(U(n), gp, (nuint)gates.Length, &count, &d), &d);
        }
        return FromNative(g, (int)count);
    }

    /// <summary>Move Pauli string p forward through the gates. The string changes in place.</summary>
    public static void PropagatePauli(ReadOnlySpan<Gate> gates, PauliString p)
    {
        NGate[] g = ToNative(gates);
        using var pp = new PinS(p);
        NDetail d = default;
        fixed (NGate* gp = g)
        {
            Check(Native.rm_pauli_propagate_pauli(gp, (nuint)gates.Length, pp.P, &d), &d);
        }
        pp.ReadBack();
    }

    /// <summary>Move Pauli string p backward through the gates. The string changes in place.</summary>
    public static void PropagatePauliBack(ReadOnlySpan<Gate> gates, PauliString p)
    {
        NGate[] g = ToNative(gates);
        using var pp = new PinS(p);
        NDetail d = default;
        fixed (NGate* gp = g)
        {
            Check(Native.rm_pauli_propagate_pauli_back(gp, (nuint)gates.Length, pp.P, &d), &d);
        }
        pp.ReadBack();
    }

    /// <summary>A circuit that turns Pauli string p into a single Z.</summary>
    public static ZCircuit PauliToZCircuit(PauliString p)
    {
        int bound = PauliToZBound(p.N);
        var g = new NGate[Math.Max(1, bound)];
        using var pp = new PinS(p);
        nuint count = 0;
        nuint target = 0;
        NDetail d = default;
        fixed (NGate* gp = g)
        {
            Check(Native.rm_pauli_pauli_to_z_circuit(pp.P, gp, (nuint)bound, &count, &target, &d), &d);
        }
        return new ZCircuit(FromNative(g, (int)count), (int)target);
    }

    /// <summary>The number of work words that the measurement functions need for n qubits.</summary>
    public static int StateWorkLen(int n) => Size(&Native.rm_pauli_state_work_len, n);

    /// <summary>The number of row words of <see cref="StabilizerCanonicalForm"/> for n qubits.</summary>
    public static int CanonicalRowsLen(int n) => Size(&Native.rm_pauli_canonical_rows_len, n);

    /// <summary>The state |0...0> of n qubits, as a tableau.</summary>
    public static Tableau ZeroState(int n)
    {
        Tableau t = NewTableau(n);
        using var pt = new PinT(t);
        NDetail d = default;
        Check(Native.rm_pauli_zero_state(pt.P, &d), &d);
        pt.ReadBack();
        return t;
    }

    /// <summary>Apply one gate to a state.</summary>
    public static void StateApplyGate(Tableau t, Gate gate)
    {
        NGate g = new NGate { Kind = (int)gate.Kind, A = U(gate.A), B = U(gate.B) };
        using var pt = new PinT(t);
        NDetail d = default;
        Check(Native.rm_pauli_state_apply_gate(pt.P, &g, &d), &d);
    }

    /// <summary>Apply a list of gates to a state, in order.</summary>
    public static void StateApplyCircuit(Tableau t, ReadOnlySpan<Gate> gates)
    {
        NGate[] g = ToNative(gates);
        using var pt = new PinT(t);
        NDetail d = default;
        fixed (NGate* gp = g)
        {
            Check(Native.rm_pauli_state_apply_circuit(pt.P, gp, (nuint)gates.Length, &d), &d);
        }
    }

    private static ulong[] StateWork(Tableau t) => new ulong[Math.Max(1, t.N < 0 ? 1 : StateWorkLen(Math.Min(t.N, MaxQubits)))];

    /// <summary>Measure qubit q in the Z basis. randomBit is used when the outcome is random.</summary>
    public static Measurement MeasureZ(Tableau t, int qubit, bool randomBit)
    {
        ulong[] work = StateWork(t);
        int outcome = 0;
        int random = 0;
        using var pt = new PinT(t);
        NDetail d = default;
        fixed (ulong* w = work)
        {
            Check(Native.rm_pauli_measure_z(pt.P, U(qubit), randomBit ? 1 : 0, w, (nuint)work.Length, &outcome, &random, &d), &d);
        }
        return new Measurement(outcome != 0, random != 0);
    }

    /// <summary>Measure a Pauli string. randomBit is used when the outcome is random.</summary>
    public static Measurement MeasurePauli(Tableau t, PauliString p, bool randomBit)
    {
        ulong[] work = StateWork(t);
        int outcome = 0;
        int random = 0;
        using var pt = new PinT(t);
        using var pp = new PinS(p);
        NDetail d = default;
        fixed (ulong* w = work)
        {
            Check(Native.rm_pauli_measure_pauli(pt.P, pp.P, randomBit ? 1 : 0, w, (nuint)work.Length, &outcome, &random, &d), &d);
        }
        return new Measurement(outcome != 0, random != 0);
    }

    /// <summary>The expectation of a Pauli string: -1, 0 or 1.</summary>
    public static int Expectation(Tableau t, PauliString p)
    {
        ulong[] work = StateWork(t);
        int o = 0;
        using var pt = new PinT(t);
        using var pp = new PinS(p);
        NDetail d = default;
        fixed (ulong* w = work)
        {
            Check(Native.rm_pauli_expectation(pt.P, pp.P, w, (nuint)work.Length, &o, &d), &d);
        }
        return o;
    }

    /// <summary>Measure qubit q in the Z basis, then flip it to |0> when the outcome is -1.</summary>
    public static Measurement ResetZ(Tableau t, int qubit, bool randomBit)
    {
        ulong[] work = StateWork(t);
        int outcome = 0;
        int random = 0;
        using var pt = new PinT(t);
        NDetail d = default;
        fixed (ulong* w = work)
        {
            Check(Native.rm_pauli_reset_z(pt.P, U(qubit), randomBit ? 1 : 0, w, (nuint)work.Length, &outcome, &random, &d), &d);
        }
        return new Measurement(outcome != 0, random != 0);
    }

    /// <summary>The unique canonical stabilizer rows of a state: the row words and the sign words.</summary>
    public static (ulong[] Rows, ulong[] Signs) StabilizerCanonicalForm(Tableau t)
    {
        int n = t.N < 0 ? 1 : Math.Min(t.N, MaxQubits);
        var rows = new ulong[Math.Max(1, CanonicalRowsLen(n))];
        var signs = new ulong[Math.Max(1, Words(n))];
        using var pt = new PinT(t);
        NDetail d = default;
        fixed (ulong* r = rows)
        fixed (ulong* s = signs)
        {
            Check(Native.rm_pauli_stabilizer_canonical_form(pt.P, r, (nuint)rows.Length, s, (nuint)signs.Length, &d), &d);
        }
        return (rows, signs);
    }

    /// <summary>True when two states have the same stabilizer group.</summary>
    public static bool StatesEqual(Tableau a, Tableau b)
    {
        ulong[] work = StateWork(a);
        int o = 0;
        using var pa = new PinT(a);
        using var pb = new PinT(b);
        NDetail d = default;
        fixed (ulong* w = work)
        {
            Check(Native.rm_pauli_states_equal(pa.P, pb.P, w, (nuint)work.Length, &o, &d), &d);
        }
        return o != 0;
    }
}
