Imports System
Imports RiceMath.Pauli

Module Example
    Sub Main()
        Dim a As PauliString = PauliLibrary.ParsePauli("XYZ")
        Dim b As PauliString = PauliLibrary.ParsePauli("ZZI")
        Console.WriteLine(PauliLibrary.Product(a, b))
        Console.WriteLine(PauliLibrary.Commutes(a, b))
    End Sub
End Module
