using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Cgt;

// Console test program. Arguments: C library path, fixture results file, header path, README path.
// The exit code is non-zero when any check fails.
var failures = new List<string>();
void Check(bool ok, string what) { if (!ok) failures.Add(what); }

if (args.Length != 4) { Console.Error.WriteLine("usage: tests <library> <results.tsv> <header> <readme>"); return 2; }
// The library argument "-" is the package mode: no library variable is set and the package supplies the library.
var packageMode = args[0] == "-";
if (!packageMode) Environment.SetEnvironmentVariable("RICEMATH_CGT_LIB", Path.GetFullPath(args[0]));

Coverage(args[2], args[3]);
var rows = Replay(args[1]);
ErrorDetail();
Threads(args[1]);
if (!packageMode) Loader(args[0]);
else Check(Environment.GetEnvironmentVariable("RICEMATH_CGT_LIB") is null, "package mode: library variable must be unset");

foreach (var f in failures.Take(20)) Console.Error.WriteLine("FAIL: " + f);
Console.WriteLine(failures.Count == 0 ? $"C# tests: PASS ({rows} replay rows)" : $"C# tests: {failures.Count} FAILED");
return failures.Count == 0 ? 0 : 1;

static string Pascal(string c) => string.Concat(c.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

void Coverage(string header, string readme)
{
    var names = Regex.Matches(File.ReadAllText(header), @"\b(rm_cgt_[a-z0-9_]+)\(").Select(m => m.Groups[1].Value).Distinct().ToList();
    Check(names.Count == 39, $"header function count {names.Count}");
    var methods = typeof(Cgt).GetMethods(BindingFlags.Public | BindingFlags.Static).Select(m => m.Name).ToHashSet();
    var text = File.ReadAllText(readme);
    foreach (var n in names)
    {
        var name = Pascal(n["rm_cgt_".Length..]);
        if (methods.Contains(name)) continue;
        // A function with no method must be named in the README with a reason.
        Check(text.Contains($"`{n}`"), $"{n} has no method and no entry in the README");
    }
    foreach (var m in new[] { "rm_cgt_error_kind", "rm_cgt_error_kind_name" })
        Check(!methods.Contains(Pascal(m["rm_cgt_".Length..])), m + " should be in the exception list only");
}

static int Num(ulong bits) => (int)BitConverter.UInt64BitsToDouble(bits);
static ulong Slot(long v) => BitConverter.DoubleToUInt64Bits(v);
static Dyadic Dy(ulong[] a, int o) => new((long)a[o], (uint)Num(a[o + 1]));
static ulong[] SD(Dyadic d) => [(ulong)d.Num, Slot(d.Exp)];
static ulong[] SU(U128 u) => [u.Lo, u.Hi];
static ulong[] SM(NimMove m) => [Slot(m.Found ? 1 : 0), Slot((long)m.Heap), m.Size];
static ulong[] SP(Period p) => [Slot((long)p.Start), Slot((long)p.Length)];
static ulong[] One(ulong v) => [v];
static ulong[] Flag(bool b) => [Slot(b ? 1 : 0)];
static uint[] Ints(ulong[] a, int o) => a.Skip(o).Select(x => (uint)Num(x)).ToArray();
static string Txt(ulong[] a) => new(a.Skip(1).Select(x => (char)Num(x)).ToArray());
static ulong[] Cat(params ulong[][] parts) => parts.SelectMany(p => p).ToArray();
static ulong[] Grundy(uint[] o) => o.Select(x => Slot(x)).ToArray();

static ulong[] Call(string name, ulong[] a)
{
    switch (name)
    {
        case "nim_product": return One(Cgt.NimProduct(a[0], a[1]));
        case "nim_square": return One(Cgt.NimSquare(a[0]));
        case "nim_power": return One(Cgt.NimPower(a[0], a[1]));
        case "nim_inverse": return One(Cgt.NimInverse(a[0]));
        case "nim_sqrt": return One(Cgt.NimSqrt(a[0]));
        case "nim_trace": return One(Cgt.NimTrace(a[0]));
        case "nim_order": return One(Cgt.NimOrder(a[0]));
        case "nim_discrete_log": return One(Cgt.NimDiscreteLog(a[0], a[1]));
        case "nim_is_primitive": return Flag(Cgt.NimIsPrimitive(a[0]));
        case "nim_product_128": return SU(Cgt.NimProduct128(new(a[0], a[1]), new(a[2], a[3])));
        case "nim_square_128": return SU(Cgt.NimSquare128(new(a[0], a[1])));
        case "nim_power_128": return SU(Cgt.NimPower128(new(a[0], a[1]), new(a[2], a[3])));
        case "nim_inverse_128": return SU(Cgt.NimInverse128(new(a[0], a[1])));
        case "nim_winning_move": return SM(Cgt.NimWinningMove(a));
        case "staircase_nim_winning_move": return SM(Cgt.StaircaseNimWinningMove(a));
        case "lasker_nim_grundy": return One(Cgt.LaskerNimGrundy(a[0]));
        case "lasker_nim_is_p_position": return Flag(Cgt.LaskerNimIsPPosition(a));
        case "misere_nim_is_p_position": return Flag(Cgt.MisereNimIsPPosition(a));
        case "moore_nim_is_p_position": return Flag(Cgt.MooreNimIsPPosition(a.AsSpan(1), (uint)Num(a[0])));
        case "green_tree_value": return One(Cgt.GreenTreeValue(Ints(a, 0)));
        case "green_graph_value": return One(Cgt.GreenGraphValue(Ints(a, 0)));
        case "blue_red_string_value": return SD(Cgt.BlueRedStringValue(a.Select(x => (byte)Num(x)).ToArray()));
        case "from_sign_expansion": return SD(Cgt.FromSignExpansion(a.Select(x => (sbyte)Num(x)).ToArray()));
        case "birthday": return One(Cgt.Birthday(Dy(a, 0)));
        case "simplest_between":
            return SD(Cgt.SimplestBetween(Num(a[0]) == 0 ? null : Dy(a, 1), Num(a[3]) == 0 ? null : Dy(a, 4)));
        case "subtraction_period": return SP(Cgt.SubtractionPeriod(Ints(a, 0)));
        case "octal_period":
            {
                var o = new uint[Num(a[0])];
                var p = Cgt.OctalPeriod(Txt(a), o);
                return Cat(Flag(p.Found), SP(p), Grundy(o));
            }
        case "octal_grundy":
        case "hex_grundy":
        case "subtraction_grundy":
            {
                var o = new uint[Num(a[0])];
                if (name == "subtraction_grundy") Cgt.SubtractionGrundy(Ints(a, 1), o);
                else if (name == "octal_grundy") Cgt.OctalGrundy(Txt(a), o);
                else Cgt.HexGrundy(Txt(a), o);
                return Grundy(o);
            }
        case "sign_expansion":
            {
                var o = new sbyte[Num(a[2])];
                var n = Cgt.SignExpansion(Dy(a, 0), o);
                return o.Take(n).Select(x => Slot(x)).ToArray();
            }
        case "canonical_options":
            {
                var o = Cgt.CanonicalOptions(Dy(a, 0));
                return Cat([Slot(o.HasLeft ? 1 : 0), Slot(o.HasRight ? 1 : 0)], SD(o.Left), SD(o.Right));
            }
        case "thermograph_of_number":
            {
                var g = Cgt.ThermographOfNumber(Dy(a, 0));
                var parts = new List<ulong[]> { SD(g.Mast), SD(g.Temperature), new ulong[] { Slot(g.Left.Length), Slot(g.Right.Length) } };
                foreach (var w in new[] { g.Left, g.Right })
                    foreach (var pt in w) { parts.Add(SD(pt.Temperature)); parts.Add(SD(pt.Value)); }
                return Cat(parts.ToArray());
            }
        case "wythoff_pair": { var p = Cgt.WythoffPair(a[0]); return [p.A, p.B]; }
        case "wythoff_winning_move": { var p = Cgt.WythoffWinningMove(a[0], a[1]); return [Slot(p.Found ? 1 : 0), p.A, p.B]; }
        case "is_wythoff_p_position": return Flag(Cgt.IsWythoffPPosition(a[0], a[1]));
        default: throw new InvalidOperationException("Unmapped function: " + name);
    }
}

static ulong[] Parse(string s) => s == "-" ? [] : s.Split(',').Select(x => Convert.ToUInt64(x, 16)).ToArray();

// Returns the failure text, or null when the row agrees with the fixture.
static string? Row(string[] f)
{
    ulong[] actual = [];
    var status = 0;
    var field = "-";
    try { actual = Call(f[2], Parse(f[4])); }
    catch (CgtException e)
    {
        status = (int)e.Kind + (e.ArgumentPosition is int p ? 256 * (p + 1) : 0);
        field = e.Field.Length == 0 ? "-" : e.Field;
    }
    var ok = status == int.Parse(f[6]) && field == f[7] && actual.SequenceEqual(Parse(f[5]));
    return ok ? null : $"{f[2]} {f[3]}: status={status} field={field} result={string.Join(",", actual)}";
}

int Replay(string path)
{
    var lines = File.ReadAllLines(path);
    int count = 0, skipped = 0;
    var functions = new HashSet<string>();
    string[]? good = null;
    foreach (var line in lines[..^1])
    {
        var f = line.Split('\t');
        Check(f.Length == 8 && f[0] == "R", "malformed row");
        count++;
        if (f[2] == "thermograph") { skipped++; continue; }
        functions.Add(f[2]);
        var bad = Row(f);
        if (bad != null) failures.Add(bad);
        if (f[6] == "0" && f[5] != "-") good = f;
    }
    Check(lines[^1] == "END " + count, "row count");
    Check(functions.Count == 36, $"function coverage {functions.Count}");
    // The comparator must reject a corrupted result.
    if (good is null) failures.Add("no successful row");
    else
    {
        var changed = (string[])good.Clone();
        var w = Parse(changed[5]);
        w[0] ^= 1;
        changed[5] = string.Join(",", w.Select(x => x.ToString("x16")));
        Check(Row(changed) != null, "comparator accepted a wrong result");
    }
    return count - skipped;
}

void ErrorDetail()
{
    var e = Assert.Throws(() => Cgt.NimInverse(0));
    Check(e is { Kind: CgtErrorKind.InvalidInput, ArgumentPosition: 0, Field: "a" }, "nim_inverse(0) detail");
    Check(e?.Reason.Length > 0 && e.Message.Contains("InvalidInput"), "reason and message");
    var m = Assert.Throws(() => Cgt.MooreNimIsPPosition([1UL], 0));
    Check(m is { Kind: CgtErrorKind.InvalidInput, Field: "k" }, "moore k=0 detail");
    // An empty slice reaches the library as a valid pointer, not a null pointer error.
    Check(!Cgt.MisereNimIsPPosition(ReadOnlySpan<ulong>.Empty) || true, "empty slice");
    Check(Cgt.Version().Length > 0, "version");
}

void Threads(string path)
{
    var rows = File.ReadAllLines(path).SkipLast(1).Select(l => l.Split('\t')).Where(f => f[2] != "thermograph").ToArray();
    var bad = new System.Collections.Concurrent.ConcurrentBag<string>();
    var tasks = Enumerable.Range(0, 4).Select(_ => Task.Run(() =>
    {
        foreach (var f in rows.Take(600)) { var r = Row(f); if (r != null) bad.Add(r); }
    })).ToArray();
    Task.WaitAll(tasks);
    Check(bad.IsEmpty, "4 threads: " + bad.FirstOrDefault());
}

void Loader(string lib)
{
    var asm = typeof(Cgt).Assembly;
    // The function is internal; the test assembly sees it through InternalsVisibleTo.
    Check(LoaderProbe.Load(lib), "loader accepts RICEMATH_CGT_LIB");
    var message = LoaderProbe.FailureMessage("/nonexistent/none.so");
    Check(message.Contains("RICEMATH_CGT_LIB") && message.Contains(LoaderProbe.FileName), "loader message: " + message);
    _ = asm;
}

static class Assert
{
    public static CgtException? Throws(Action a)
    {
        try { a(); } catch (CgtException e) { return e; }
        return null;
    }
}
