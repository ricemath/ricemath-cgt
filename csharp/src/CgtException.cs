using System.Runtime.InteropServices;

namespace RiceMath.Cgt;

/// <summary>The kind of an error of the C library.</summary>
public enum CgtErrorKind
{
    /// <summary>An argument is not valid.</summary>
    InvalidInput = 1,
    /// <summary>The input is valid, but no value exists.</summary>
    NoValue = 2,
    /// <summary>A required pointer was null.</summary>
    NullPointer = 3,
    /// <summary>The library stopped a panic at its boundary.</summary>
    Panic = 4,
    /// <summary>An error that has no other kind.</summary>
    UnknownError = 5,
}

/// <summary>Raised when the C library rejects a call. It holds the error detail of the library.</summary>
public sealed class CgtException : Exception
{
    internal CgtException(CgtErrorKind kind, int? argument, string field, string reason, ulong? expected, ulong? found, ulong? index, double? expectedValue, double? foundValue)
        : base(Format(kind, argument, field, reason))
    {
        Kind = kind;
        ArgumentPosition = argument;
        Field = field;
        Reason = reason;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }

    /// <summary>The error kind.</summary>
    public CgtErrorKind Kind { get; }
    /// <summary>The zero-based position of the argument at fault, or null when unknown.</summary>
    public int? ArgumentPosition { get; }
    /// <summary>The name of the field at fault, or an empty string.</summary>
    public string Field { get; }
    /// <summary>The reason given by the library.</summary>
    public string Reason { get; }
    /// <summary>The expected count or limit, when the library gives one.</summary>
    public ulong? Expected { get; }
    /// <summary>The count or value found, when the library gives one.</summary>
    public ulong? Found { get; }
    /// <summary>The element index at fault, when the library gives one.</summary>
    public ulong? Index { get; }
    /// <summary>The expected floating point value, when the library gives one.</summary>
    public double? ExpectedValue { get; }
    /// <summary>The floating point value found, when the library gives one.</summary>
    public double? FoundValue { get; }

    private static string Format(CgtErrorKind kind, int? argument, string field, string reason)
    {
        var text = $"{kind}: {reason}";
        if (field.Length > 0) text += $" (field {field})";
        if (argument is int a) text += $" (argument {a})";
        return text;
    }

    internal static unsafe void Check(int status, in NativeDetail d)
    {
        if (status == 0) return;
        int raw = status & 0xFF;
        var kind = raw is >= 1 and <= 5 ? (CgtErrorKind)raw : CgtErrorKind.UnknownError;
        int pos = (status >> 8) - 1;
        string field, reason;
        fixed (byte* f = d.field) field = Marshal.PtrToStringUTF8((nint)f) ?? string.Empty;
        fixed (byte* r = d.reason) reason = Marshal.PtrToStringUTF8((nint)r) ?? string.Empty;
        throw new CgtException(kind, pos >= 0 ? pos : null, field, reason,
            (d.set & 1) != 0 ? d.expected : null, (d.set & 2) != 0 ? d.found : null,
            (d.set & 4) != 0 ? d.index : null, (d.set & 8) != 0 ? d.expected_value : null,
            (d.set & 16) != 0 ? d.found_value : null);
    }
}
