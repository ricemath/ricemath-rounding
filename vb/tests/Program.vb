Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports RiceMath.Rounding

Module Program
    Private Sub Check(ok As Boolean, what As String)
        If Not ok Then
            Throw New InvalidOperationException("FAIL: " & what)
        End If
    End Sub

    Private Function FindRoot() As String
        Dim dir As String = AppContext.BaseDirectory
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir, "capi", "include", "ricemath_rounding.h"))
            dir = Path.GetDirectoryName(dir)
        End While
        If dir Is Nothing Then
            Throw New InvalidOperationException("repository root not found")
        End If
        Return dir
    End Function

    Private Function Number(t As String) As Double
        Select Case t
            Case "nan" : Return Double.NaN
            Case "inf" : Return Double.PositiveInfinity
            Case "-inf" : Return Double.NegativeInfinity
            Case Else : Return Double.Parse(t, CultureInfo.InvariantCulture)
        End Select
    End Function

    Private Function Mode(t As String) As RoundingMode
        Return CType([Enum].Parse(GetType(RoundingMode), t.Replace("_", String.Empty), True), RoundingMode)
    End Function

    Private Function Read(t As String) As Reading
        Return CType([Enum].Parse(GetType(Reading), t, True), Reading)
    End Function

    Private Function Int64Of(t As String) As Long
        Return Long.Parse(t, CultureInfo.InvariantCulture)
    End Function

    Private Function Call1(fn As String, a As String()) As Object
        If fn = "divide_rounded" Then
            Return Rounding.DivideRounded(Int64Of(a(0)), Int64Of(a(1)), Mode(a(2)))
        End If
        If fn = "format_fixed" Then
            Return Rounding.WriteFixed(Number(a(0)), Int64Of(a(1)), Mode(a(2)), Read(a(3)))
        End If
        If fn = "format_scientific" Then
            Return Rounding.WriteScientific(Number(a(0)), Int64Of(a(1)), Mode(a(2)), Read(a(3)))
        End If
        Dim x As Double = Number(a(1))
        Dim m As RoundingMode = Mode(a(3))
        Dim r As Reading = Read(a(4))
        If a(0) = "f32" Then
            Dim xs As Single = CSng(x)
            Select Case fn
                Case "round_decimals" : Return Rounding.RoundDecimals(xs, CInt(Int64Of(a(2))), m, r)
                Case "round_significant" : Return Rounding.RoundSignificant(xs, Int64Of(a(2)), m, r)
                Case "round_to_multiple" : Return Rounding.RoundToMultiple(xs, CSng(Number(a(2))), m, r)
            End Select
        Else
            Select Case fn
                Case "round_decimals" : Return Rounding.RoundDecimals(x, CInt(Int64Of(a(2))), m, r)
                Case "round_significant" : Return Rounding.RoundSignificant(x, Int64Of(a(2)), m, r)
                Case "round_to_multiple" : Return Rounding.RoundToMultiple(x, Number(a(2)), m, r)
            End Select
        End If
        Throw New InvalidOperationException(fn)
    End Function

    Private Function Replay(row As String) As Integer
        If row.Length = 0 Then
            Return 0
        End If
        Dim cols As String() = row.Split(ControlChars.Tab)
        Dim actual As Object
        Try
            actual = Call1(cols(0), cols(1).Split(";"c))
        Catch e As RoundingException
            Check(String.Equals(e.Kind.ToString(), cols(2), StringComparison.OrdinalIgnoreCase) _
                  AndAlso e.Argument.Length > 0 AndAlso e.Reason.Length > 0, row & ": " & e.Message)
            Return 1
        End Try
        Check(cols(2).Length = 0, "missing error: " & row)
        If TypeOf actual Is Single Then
            Check(BitConverter.SingleToInt32Bits(DirectCast(actual, Single)) = BitConverter.SingleToInt32Bits(CSng(Number(cols(3)))), row)
        ElseIf TypeOf actual Is Double Then
            Check(BitConverter.DoubleToInt64Bits(DirectCast(actual, Double)) = BitConverter.DoubleToInt64Bits(Number(cols(3))), row)
        Else
            Check(Convert.ToString(actual, CultureInfo.InvariantCulture) = cols(3), row & ": " & Convert.ToString(actual, CultureInfo.InvariantCulture))
        End If
        Return 0
    End Function

    Private Sub Forms()
        Check(Rounding.RoundDecimals(2.5, 0, RoundingMode.HalfEven, Reading.Exact) = 2.0, "double form")
        Check(Rounding.RoundDecimals(2.5F, 0, RoundingMode.HalfUp, Reading.Exact) = 3.0F, "Single form")
        Check(Rounding.WriteFixed(2.675, 2, RoundingMode.HalfUp, Reading.Shortest) = "2.68", "fixed text")
        Check(Rounding.WriteScientific(1234.0F, 2, RoundingMode.HalfEven, Reading.Exact) = "1.23e3", "scientific text")
        Check(Rounding.DivideRounded(5, 2, RoundingMode.HalfEven) = 2L, "whole numbers")
    End Sub

    Private Sub Errors()
        Dim caught As RoundingException = Nothing
        Try
            Rounding.DivideRounded(1, 0, RoundingMode.HalfEven)
        Catch e As RoundingException
            caught = e
        End Try
        Check(caught IsNot Nothing, "missing error")
        Check(caught.Kind = RoundingErrorKind.Input AndAlso caught.Argument = "b" AndAlso caught.Reason.Length > 0, "error kind and field")
        Check(Rounding.DivideRounded(5, 2, RoundingMode.HalfEven) = 2L, "recovery after error")
    End Sub

    Private Sub Coverage(root As String)
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim names As String() = {"RoundDecimals", "RoundSignificant", "RoundToMultiple", "DivideRounded", "WriteFixed", "WriteScientific"}
        For Each name As String In names
            Dim found As Boolean = False
            For Each m As MethodInfo In GetType(Rounding).GetMethods(BindingFlags.Public Or BindingFlags.Static)
                If m.Name = name Then
                    found = True
                End If
            Next
            Check(found, "assembly has " & name)
            Check(page.Contains("`" & name & "(", StringComparison.Ordinal), "page lists " & name)
        Next
        Check(page.Contains("<!-- user-page -->", StringComparison.Ordinal) AndAlso page.Contains("## Errors", StringComparison.Ordinal) _
              AndAlso page.Contains("## Release notes", StringComparison.Ordinal), "page sections")
    End Sub

    Function Main(args As String()) As Integer
        Try
            Dim root As String = FindRoot()
            Dim clock As Stopwatch = Stopwatch.StartNew()
            Coverage(root)
            Forms()
            Errors()
            Dim rows As String() = File.ReadAllLines(Path.Combine(root, "tests", "fixtures", "values.tsv"))
            Dim rejected As Integer = 0
            For i As Integer = 2 To rows.Length - 1
                rejected += Replay(rows(i))
            Next
            Check(clock.Elapsed < TimeSpan.FromMinutes(1), "tests exceeded one minute")
            Console.WriteLine($"Visual Basic PASS: coverage, {rows.Length - 2} fixtures ({rejected} rejected), errors")
            Return 0
        Catch e As Exception
            Console.Error.WriteLine(e)
            Return 1
        End Try
    End Function
End Module
