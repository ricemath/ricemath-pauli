package main;
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Pauli ();
use Math::RiceMath::Pauli::FFI;
require Test2::V0;
Test2::V0->import();

# Given each platform, when names are listed, then the filename matches it.
is( [ Math::RiceMath::Pauli::FFI::library_names('MSWin32') ],
    [qw(ricemath_pauli_capi.dll libricemath_pauli_capi.dll)],
    'MSWin32 names'
);
for my $case ( [ darwin => 'libricemath_pauli_capi.dylib' ],
    [ linux => 'libricemath_pauli_capi.so' ] )
{
    is( [ Math::RiceMath::Pauli::FFI::library_names( $case->[0] ) ],
        [ $case->[1] ], "$case->[0] name" );
}

# Given a missing RICEMATH_PAULI_LIB, when searching, then LibraryNotFound names it.
{
    local $ENV{RICEMATH_PAULI_LIB} = '/nonexistent/ricemath/lib.so';
    my $error = dies( sub { Math::RiceMath::Pauli::FFI::find_library() } );
    like( "$error", qr/RICEMATH_PAULI_LIB/x, 'error names the variable' );
}

# Given no variable, when searching, then it finds a file or names the releases URL.
{
    local $ENV{RICEMATH_PAULI_LIB} = undef;
    my $found = eval { Math::RiceMath::Pauli::FFI::find_library() };
    if ($found) { ok( -f $found, 'library found' ); }
    else {
        like(
            "$@",
            qr{https://github[.]com/ricemath/ricemath-pauli/releases}x,
            'error names releases'
        );
    }
}

# Given a native library, when core functions run, then they answer.
my $lib = $ENV{RICEMATH_PAULI_LIB};
if ( defined $lib && -f $lib ) {
    is( Math::RiceMath::Pauli::words(64), 1, 'words(64)' );
    is( Math::RiceMath::Pauli::words(65), 2, 'words(65)' );
}
else {
    diag('no native library: live FFI calls skipped');
}
done_testing();
1;
