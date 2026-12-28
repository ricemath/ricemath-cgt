Imports RiceMath.Cgt

Module Program
    Sub Main()
        Console.WriteLine(Cgt.NimProduct(2UL, 3UL))
        Dim pair As Pair = Cgt.WythoffPair(3UL)
        Console.WriteLine("{0} {1}", pair.A, pair.B)
        Dim value As Dyadic = Cgt.BlueRedStringValue(New Byte() {1, 1, 0})
        Console.WriteLine("{0}/2^{1}", value.Num, value.Exp)
        Try
            Cgt.NimInverse(0UL)
        Catch e As CgtException
            Console.WriteLine("{0} {1}: {2}", e.Kind, e.Field, e.Reason)
        End Try
    End Sub
End Module
