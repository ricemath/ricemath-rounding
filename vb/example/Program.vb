Imports RiceMath.Rounding

Module Program
    Sub Main()
        Console.WriteLine(Rounding.RoundDecimals(2.5, 0, RoundingMode.HalfEven, Reading.Exact))
        Console.WriteLine(Rounding.WriteFixed(2.675, 2, RoundingMode.HalfUp, Reading.Shortest))
        Try
            Rounding.DivideRounded(1, 0, RoundingMode.HalfEven)
        Catch ex As RoundingException
            Console.WriteLine($"{ex.Kind}: {ex.Argument}")
        End Try
    End Sub
End Module
