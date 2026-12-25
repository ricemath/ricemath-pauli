using System;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Pauli;

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NStr
{
    public nuint N;
    public ulong* X;
    public ulong* Z;
    public uint Phase;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NTab
{
    public nuint N;
    public ulong* Bits;
    public ulong* Signs;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NGate
{
    public int Kind;
    public nuint A;
    public nuint B;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}

/// <summary>Raw calls of the C library, and the loader.</summary>
internal static unsafe partial class Native
{
    internal const string Lib = "ricemath_pauli_capi";
    internal const string EnvVar = "RICEMATH_PAULI_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_pauli_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_pauli_capi.dylib"
        : "libricemath_pauli_capi.so";

    private static string Rid()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.OSArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        return os + "-" + arch;
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Lib)
        {
            return IntPtr.Zero;
        }
        string? env = Environment.GetEnvironmentVariable(EnvVar);
        if (!string.IsNullOrEmpty(env))
        {
            if (NativeLibrary.TryLoad(env, out IntPtr h))
            {
                return h;
            }
            throw Missing("the file named by " + EnvVar + " could not be loaded");
        }
        string baseDir = AppContext.BaseDirectory;
        string[] candidates =
        {
            Path.Combine(baseDir, "runtimes", Rid(), "native", FileName),
            Path.Combine(baseDir, FileName),
        };
        foreach (string c in candidates)
        {
            if (File.Exists(c) && NativeLibrary.TryLoad(c, out IntPtr h))
            {
                return h;
            }
        }
        if (NativeLibrary.TryLoad(FileName, assembly, path, out IntPtr s))
        {
            return s;
        }
        throw Missing("no library was found");
    }

    private static DllNotFoundException Missing(string why) =>
        new DllNotFoundException(
            "The C library of RiceMath.Pauli was not loaded: " + why + ". Set the environment variable "
            + EnvVar + " to the full path of the file " + FileName + ".");

    [LibraryImport(Lib)] internal static partial int rm_pauli_words(nuint n, nuint* o, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_tableau_bits_len(nuint n, nuint* o, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_tableau_signs_len(nuint n, nuint* o, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_synthesis_bound(nuint n, nuint* o, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_pauli_to_z_bound(nuint n, nuint* o, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_identity(NStr* o, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_letter(NStr* p, nuint q, int* o, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_set_letter(NStr* p, nuint q, int letter, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_weight(NStr* p, nuint* o, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_support(NStr* p, nuint* o, nuint len, nuint* count, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_product(NStr* a, NStr* b, NStr* o, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_symplectic_inner_product(NStr* a, NStr* b, byte* o, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_commutes(NStr* a, NStr* b, int* o, NDetail* d);

    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_h(NTab* t, nuint q, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_s(NTab* t, nuint q, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_s_dag(NTab* t, nuint q, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_x(NTab* t, nuint q, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_y(NTab* t, nuint q, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_z(NTab* t, nuint q, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_sqrt_x(NTab* t, nuint q, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_sqrt_x_dag(NTab* t, nuint q, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_sqrt_y(NTab* t, nuint q, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_sqrt_y_dag(NTab* t, nuint q, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_cx(NTab* t, nuint a, nuint b, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_cy(NTab* t, nuint a, nuint b, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_cz(NTab* t, nuint a, nuint b, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_swap(NTab* t, nuint a, nuint b, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_iswap(NTab* t, nuint a, nuint b, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_iswap_dag(NTab* t, nuint a, nuint b, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_sqrt_xx(NTab* t, nuint a, nuint b, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_sqrt_xx_dag(NTab* t, nuint a, nuint b, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_sqrt_yy(NTab* t, nuint a, nuint b, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_sqrt_yy_dag(NTab* t, nuint a, nuint b, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_sqrt_zz(NTab* t, nuint a, nuint b, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_sqrt_zz_dag(NTab* t, nuint a, nuint b, NDetail* d);

    [LibraryImport(Lib)] internal static partial int rm_pauli_tableau_identity(NTab* o, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_is_symplectic(nuint n, ulong* bits, nuint len, int* o, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_tableau_row(NTab* t, nuint r, NStr* o, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_gate(NTab* t, NGate* g, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_apply_circuit(NTab* t, NGate* g, nuint len, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_conjugate(NTab* t, NStr* p, NStr* o, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_conjugate_inverse(NTab* t, NStr* p, NStr* o, ulong* work, nuint len, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_compose(NTab* a, NTab* b, NTab* o, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_inverse(NTab* t, NTab* o, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_random_clifford(NTab* o, delegate* unmanaged[Cdecl]<void*, ulong> rng, void* ctx, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_random_pauli(NStr* o, delegate* unmanaged[Cdecl]<void*, ulong> rng, void* ctx, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_random_pauli_nonidentity(NStr* o, delegate* unmanaged[Cdecl]<void*, ulong> rng, void* ctx, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_synthesize(NTab* t, NTab* work, NGate* g, nuint len, nuint* count, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_parse_pauli(byte* s, nuint len, NStr* o, nuint words, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_parse_pauli_sparse(byte* s, nuint len, nuint n, NStr* o, nuint words, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_parse_pauli_reversed(byte* s, nuint len, NStr* o, nuint words, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_write_pauli(NStr* p, byte* buf, nuint len, nuint* outLen, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_write_pauli_sparse(NStr* p, byte* buf, nuint len, nuint* outLen, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_write_pauli_reversed(NStr* p, byte* buf, nuint len, nuint* outLen, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_parse_tableau(byte* s, nuint len, NTab* o, nuint bits, nuint signs, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_write_tableau(NTab* t, byte* buf, nuint len, nuint* outLen, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_invert_circuit(nuint n, NGate* g, nuint len, NGate* o, nuint outLen, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_cancel_inverse_pairs(nuint n, NGate* g, nuint len, nuint* count, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_propagate_pauli(NGate* g, nuint len, NStr* p, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_propagate_pauli_back(NGate* g, nuint len, NStr* p, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_pauli_to_z_circuit(NStr* p, NGate* g, nuint len, nuint* count, nuint* target, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_state_work_len(nuint n, nuint* o, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_canonical_rows_len(nuint n, nuint* o, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_zero_state(NTab* o, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_state_apply_gate(NTab* t, NGate* g, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_state_apply_circuit(NTab* t, NGate* g, nuint len, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_measure_z(NTab* t, nuint q, int bit, ulong* work, nuint len, int* outcome, int* random, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_measure_pauli(NTab* t, NStr* p, int bit, ulong* work, nuint len, int* outcome, int* random, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_expectation(NTab* t, NStr* p, ulong* work, nuint len, int* o, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_reset_z(NTab* t, nuint q, int bit, ulong* work, nuint len, int* outcome, int* random, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_stabilizer_canonical_form(NTab* t, ulong* rows, nuint rowsLen, ulong* signs, nuint signsLen, NDetail* d);
    [LibraryImport(Lib)] internal static partial int rm_pauli_states_equal(NTab* a, NTab* b, ulong* work, nuint len, int* o, NDetail* d);
    [LibraryImport(Lib)] internal static partial nint rm_pauli_version();
}
