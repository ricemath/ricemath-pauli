Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports RiceMath.Pauli

' A plain test program for the Visual Basic use of the C# assembly. It returns 1 when a check fails.
Module Program
    Private failures As Integer
    Private checks As Integer

    Private Sub Expect(ok As Boolean, what As String)
        checks += 1
        If Not ok Then
            failures += 1
            Console.Error.WriteLine("FAIL: " & what)
        End If
    End Sub

    Private Function FindRoot() As String
        Dim dir As String = Environment.GetEnvironmentVariable("RICEMATH_PAULI_REPO")
        If Not String.IsNullOrEmpty(dir) Then
            Return dir
        End If
        Dim d As DirectoryInfo = New DirectoryInfo(Directory.GetCurrentDirectory())
        While d IsNot Nothing AndAlso Not File.Exists(Path.Combine(d.FullName, "capi", "include", "ricemath_pauli.h"))
            d = d.Parent
        End While
        If d Is Nothing Then
            Throw New InvalidOperationException("The repository root was not found; set RICEMATH_PAULI_REPO.")
        End If
        Return d.FullName
    End Function

    Private Function Rows(root As String, fileName As String) As List(Of String())
        Dim result As New List(Of String())()
        Dim first As Boolean = True
        For Each line As String In File.ReadAllLines(Path.Combine(root, "tests", "fixtures", fileName))
            If line.Length = 0 OrElse line.StartsWith("#", StringComparison.Ordinal) Then
                Continue For
            End If
            If first Then
                first = False
                Continue For
            End If
            result.Add(line.Split(ControlChars.Tab))
        Next
        Return result
    End Function

    Private Function Pascal(snake As String) As String
        Dim sb As New System.Text.StringBuilder()
        For Each w As String In snake.Split("_"c)
            If w.Length > 0 Then
                sb.Append(Char.ToUpperInvariant(w(0))).Append(w.Substring(1))
            End If
        Next
        Return sb.ToString()
    End Function

    Private Function ParseGate(cmd As String) As Gate
        Dim f As String() = cmd.Split(" "c)
        Dim kind As GateKind
        Select Case f(0)
            Case "H" : kind = GateKind.H
            Case "S" : kind = GateKind.S
            Case "SDG" : kind = GateKind.SDag
            Case "X" : kind = GateKind.X
            Case "Y" : kind = GateKind.Y
            Case "Z" : kind = GateKind.Z
            Case "CX" : kind = GateKind.CX
            Case "CZ" : kind = GateKind.CZ
            Case "SWAP" : kind = GateKind.Swap
            Case Else : Throw New InvalidOperationException("gate name " & f(0))
        End Select
        Dim b As Integer = 0
        If f.Length > 2 Then
            b = Index(f(2))
        End If
        Return New Gate(kind, Index(f(1)), b)
    End Function

    ' An index above the range of Integer is out of range for the library: pass the largest Integer.
    Private Function Index(text As String) As Integer
        Dim v As Integer
        If Integer.TryParse(text, NumberStyles.Integer, CultureInfo.InvariantCulture, v) Then
            Return v
        End If
        Return Integer.MaxValue
    End Function

    ' Form: numbers only. The sizes of storage, replayed from sizes.tsv.
    Private Sub TestNumbers(root As String)
        For Each r As String() In Rows(root, "sizes.tsv")
            Dim n As Integer
            If Not Integer.TryParse(r(1), NumberStyles.Integer, CultureInfo.InvariantCulture, n) Then
                Continue For
            End If
            Dim got As String
            Try
                Dim v As Integer
                Select Case r(0)
                    Case "words" : v = PauliLibrary.Words(n)
                    Case "tableau_bits_len" : v = PauliLibrary.TableauBitsLen(n)
                    Case "tableau_signs_len" : v = PauliLibrary.TableauSignsLen(n)
                    Case Else : v = PauliLibrary.SynthesisBound(n)
                End Select
                got = v.ToString(CultureInfo.InvariantCulture)
            Catch e As PauliException
                got = "ERROR"
            End Try
            Expect(got = r(2), "sizes " & r(0) & " " & r(1) & ": got " & got & " expected " & r(2))
        Next
    End Sub

    ' Form: structure (a Gate record) and array (a circuit), replayed from gates.tsv.
    Private Sub TestGates(root As String)
        Dim count As Integer = 0
        For Each r As String() In Rows(root, "gates.tsv")
            count += 1
            If count Mod 5 <> 0 Then
                Continue For
            End If
            Dim useArray As Boolean = (count Mod 2 = 0)
            Dim got As String
            Try
                Dim t As Tableau = PauliLibrary.ParseTableau(r(1))
                If useArray Then
                    PauliLibrary.ApplyCircuit(t, New Gate() {ParseGate(r(0))})
                Else
                    PauliLibrary.ApplyGate(t, ParseGate(r(0)))
                End If
                got = PauliLibrary.WriteTableau(t)
            Catch e As PauliException
                got = "ERROR"
            End Try
            Expect(got = r(2), "gate " & r(0) & " on " & r(1) & ": got " & got)
        Next
        Expect(count > 1000, "gate rows replayed: " & count.ToString(CultureInfo.InvariantCulture))
    End Sub

    ' Form: array of numbers. Support lists the qubits with a letter other than I.
    Private Sub TestArray(root As String)
        Dim p As PauliString = PauliLibrary.ParsePauli("+XIZ")
        Dim s As Integer() = PauliLibrary.Support(p)
        Expect(s.SequenceEqual(New Integer() {0, 2}), "support of +XIZ")
        For Each r As String() In Rows(root, "text.tsv")
            If r(0) <> "parse_pauli" OrElse r(2) = "ERROR" Then
                Continue For
            End If
            Dim q As PauliString = PauliLibrary.ParsePauli(r(1))
            Dim letters As String = r(2).TrimStart("+"c, "-"c, "i"c)
            Dim want As New List(Of Integer)()
            For i As Integer = 0 To letters.Length - 1
                If letters(i) <> "I"c Then
                    want.Add(i)
                End If
            Next
            Expect(PauliLibrary.Support(q).SequenceEqual(want), "support of " & r(1))
        Next
    End Sub

    ' Form: record. Measurement has an outcome and a flag, replayed from the state data.
    Private Sub TestRecord(root As String)
        Dim count As Integer = 0
        For Each line As String In File.ReadAllLines(Path.Combine(root, "tests", "data", "state_measure.tsv"))
            If line.Length = 0 OrElse line.StartsWith("#", StringComparison.Ordinal) Then
                Continue For
            End If
            Dim f As String() = line.Split(ControlChars.Tab)
            If f(0) <> "z" Then
                Continue For
            End If
            Dim n As Integer = Integer.Parse(f(1), CultureInfo.InvariantCulture)
            Dim t As Tableau = PauliLibrary.ZeroState(n)
            If f(2) <> "-" Then
                Dim gates As New List(Of Gate)()
                For Each g As String In f(2).Split(";"c)
                    gates.Add(ParseGate(g))
                Next
                PauliLibrary.StateApplyCircuit(t, gates.ToArray())
            End If
            Dim m As Measurement = PauliLibrary.MeasureZ(t, f(3).IndexOf("Z"c) - 1, f(4) = "1")
            Expect(m.Equals(New Measurement(f(5) = "1", f(6) = "1")), "measurement " & line)
            count += 1
        Next
        Expect(count > 10, "measurement rows replayed: " & count.ToString(CultureInfo.InvariantCulture))
    End Sub

    ' Form: rejected input. The exception has the kind and the field.
    Private Sub TestErrors()
        Try
            PauliLibrary.ParsePauli("XQZ")
            Expect(False, "parse error expected")
        Catch e As PauliException
            Expect(e.Kind = ErrorKind.Parse, "parse error kind: " & e.Kind.ToString())
            Expect(e.Message.Length > 0, "the exception has a message")
        End Try
        Try
            PauliLibrary.TableauBitsLen(0)
            Expect(False, "invalid input expected")
        Catch e As PauliException
            Expect(e.Kind = ErrorKind.InvalidInput, "invalid input kind: " & e.Kind.ToString())
            Expect(e.Field = "n", "the field is n: " & e.Field)
        End Try
    End Sub

    ' Each function name of the page exists in the assembly.
    Private Sub TestPage(root As String)
        Dim text As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim notHere As New HashSet(Of String)()
        For Each line As String In text.Split(ControlChars.Lf)
            If line.StartsWith("Not in this language:", StringComparison.Ordinal) Then
                For Each x As String In line.Substring("Not in this language:".Length).Split(","c)
                    notHere.Add(x.Trim())
                Next
            End If
        Next
        Dim methods As MethodInfo() = GetType(PauliLibrary).GetMethods(BindingFlags.Public Or BindingFlags.Static)
        Dim seen As Integer = 0
        For Each line As String In text.Split(ControlChars.Lf)
            If line.StartsWith("### ", StringComparison.Ordinal) Then
                Dim name As String = line.Substring(4).Trim()
                If notHere.Contains(name) Then
                    Continue For
                End If
                seen += 1
                Expect(methods.Any(Function(m) m.Name = Pascal(name)), "page function " & name & " exists in the assembly")
            End If
        Next
        Expect(seen > 50, "the page lists its functions: " & seen.ToString(CultureInfo.InvariantCulture))
    End Sub

    Function Main() As Integer
        Dim root As String = FindRoot()
        TestNumbers(root)
        TestGates(root)
        TestArray(root)
        TestRecord(root)
        TestErrors()
        TestPage(root)
        Console.WriteLine(checks.ToString(CultureInfo.InvariantCulture) & " checks, " & failures.ToString(CultureInfo.InvariantCulture) & " failures")
        Return If(failures = 0, 0, 1)
    End Function
End Module
