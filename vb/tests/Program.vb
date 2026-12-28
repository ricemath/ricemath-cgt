Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Cgt

' Console test program. Arguments: C library path, replay data file, page file.
' It replays the rows of the data that the C# tests replay, for one function of each form
' the C# class has: numbers only, array in, array out, record, and a rejected input.
' The exit code is 1 when a check fails.
Module Program
    Private ReadOnly Failures As New List(Of String)

    Private Sub Check(ok As Boolean, what As String)
        If Not ok Then Failures.Add(what)
    End Sub

    Private Function Num(bits As ULong) As Integer
        Return CInt(BitConverter.UInt64BitsToDouble(bits))
    End Function

    Private Function Slot(v As Long) As ULong
        Return BitConverter.DoubleToUInt64Bits(CDbl(v))
    End Function

    Private Function Parse(s As String) As ULong()
        If s = "-" Then Return New ULong() {}
        Return s.Split(","c).Select(Function(x) Convert.ToUInt64(x, 16)).ToArray()
    End Function

    ' Calls one function with the encoded inputs and returns the encoded result.
    ' Nothing means that this program has no case for the function.
    Private Function Call_(name As String, a As ULong()) As ULong()
        Select Case name
            Case "nim_product"
                Return New ULong() {Cgt.NimProduct(a(0), a(1))}
            Case "nim_inverse"
                Return New ULong() {Cgt.NimInverse(a(0))}
            Case "nim_winning_move"
                Dim m As NimMove = Cgt.NimWinningMove(a)
                Return New ULong() {Slot(If(m.Found, 1L, 0L)), Slot(CLng(m.Heap)), m.Size}
            Case "wythoff_pair"
                Dim p As Pair = Cgt.WythoffPair(a(0))
                Return New ULong() {p.A, p.B}
            Case "blue_red_string_value"
                Dim v As Dyadic = Cgt.BlueRedStringValue(a.Select(Function(x) CByte(Num(x))).ToArray())
                Return New ULong() {CULng(v.Num And &HFFFFFFFFFFFFFFFFL), Slot(v.Exp)}
            Case "octal_grundy"
                Dim code As String = New String(a.Skip(1).Select(Function(x) ChrW(Num(x))).ToArray())
                Dim o(Num(a(0)) - 1) As UInteger
                Cgt.OctalGrundy(code, o)
                Return o.Select(Function(x) Slot(x)).ToArray()
            Case Else
                Return Nothing
        End Select
    End Function

    Private Function Row(f As String()) As String
        Dim actual As ULong() = New ULong() {}
        Dim status As Integer = 0
        Dim field As String = "-"
        Try
            actual = Call_(f(2), Parse(f(4)))
        Catch e As CgtException
            status = CInt(e.Kind)
            If e.ArgumentPosition.HasValue Then status += 256 * (e.ArgumentPosition.Value + 1)
            field = If(e.Field.Length = 0, "-", e.Field)
        End Try
        Dim ok As Boolean = status = Integer.Parse(f(6)) AndAlso field = f(7) AndAlso actual.SequenceEqual(Parse(f(5)))
        If ok Then Return Nothing
        Return String.Format("{0} {1}: status={2} field={3} result={4}", f(2), f(3), status, field, String.Join(",", actual))
    End Function

    Private Function Replay(path As String) As Integer
        Dim lines As String() = File.ReadAllLines(path)
        Dim seen As New Dictionary(Of String, Integer)
        Dim errors As Integer = 0
        Dim good As String() = Nothing
        For Each line As String In lines.Take(lines.Length - 1)
            Dim f As String() = line.Split(ControlChars.Tab)
            Check(f.Length = 8 AndAlso f(0) = "R", "malformed row")
            If f.Length <> 8 Then Continue For
            If Not {"nim_product", "nim_inverse", "nim_winning_move", "wythoff_pair", "blue_red_string_value", "octal_grundy"}.Contains(f(2)) Then Continue For
            seen(f(2)) = seen.GetValueOrDefault(f(2)) + 1
            If f(6) <> "0" Then errors += 1
            Dim bad As String = Row(f)
            If bad IsNot Nothing Then Failures.Add(bad)
            If f(6) = "0" AndAlso f(5) <> "-" AndAlso good Is Nothing Then good = f
        Next
        For Each name As String In {"nim_product", "nim_inverse", "nim_winning_move", "wythoff_pair", "blue_red_string_value", "octal_grundy"}
            Check(seen.GetValueOrDefault(name) > 0, "no replay row for " & name)
        Next
        Check(errors > 0, "no rejected row was replayed")
        ' The comparator must reject a corrupted result.
        If good Is Nothing Then
            Failures.Add("no successful row")
        Else
            Dim changed As String() = CType(good.Clone(), String())
            Dim w As ULong() = Parse(changed(5))
            w(0) = w(0) Xor 1UL
            changed(5) = String.Join(",", w.Select(Function(x) x.ToString("x16")))
            Check(Row(changed) IsNot Nothing, "comparator accepted a wrong result")
        End If
        Return seen.Values.Sum()
    End Function

    Private Sub ErrorDetail()
        Dim caught As CgtException = Nothing
        Try
            Cgt.NimInverse(0UL)
        Catch e As CgtException
            caught = e
        End Try
        Check(caught IsNot Nothing, "nim_inverse(0) did not throw")
        If caught Is Nothing Then Return
        Check(caught.Kind = CgtErrorKind.InvalidInput, "nim_inverse(0) kind")
        Check(caught.Field = "a", "nim_inverse(0) field")
        Check(caught.ArgumentPosition.HasValue AndAlso caught.ArgumentPosition.Value = 0, "nim_inverse(0) position")
        Check(caught.Reason.Length > 0, "nim_inverse(0) reason")
    End Sub

    ' Each function name under "## Functions" on the page must be a public method of the assembly.
    Private Sub PageNames(readme As String)
        Dim methods As HashSet(Of String) = GetType(Cgt).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name).ToHashSet()
        Dim text As String = File.ReadAllText(readme)
        Dim start As Integer = text.IndexOf(ControlChars.Lf & "## Functions", StringComparison.Ordinal)
        Check(start >= 0, "page has no Functions section")
        If start < 0 Then Return
        Dim count As Integer = 0
        For Each m As Match In Regex.Matches(text.Substring(start), "^### ([A-Za-z0-9]+)\s*$", RegexOptions.Multiline)
            count += 1
            Check(methods.Contains(m.Groups(1).Value), "page names " & m.Groups(1).Value & ", the assembly has no such method")
        Next
        Check(count > 0, "page names no function")
    End Sub

    Function Main(args As String()) As Integer
        If args.Length <> 3 Then
            Console.Error.WriteLine("usage: tests <library> <results.tsv> <page>")
            Return 2
        End If
        Environment.SetEnvironmentVariable("RICEMATH_CGT_LIB", Path.GetFullPath(args(0)))
        Dim rows As Integer = Replay(args(1))
        ErrorDetail()
        PageNames(args(2))
        For Each f As String In Failures.Take(20)
            Console.Error.WriteLine("FAIL: " & f)
        Next
        If Failures.Count = 0 Then
            Console.WriteLine("Visual Basic tests: PASS ({0} replay rows)", rows)
            Return 0
        End If
        Console.WriteLine("Visual Basic tests: {0} FAILED", Failures.Count)
        Return 1
    End Function
End Module
