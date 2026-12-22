package main;
use 5.020;
use strict;
use warnings;
use autodie;
use File::Path qw(make_path);
use File::Spec;
use File::Temp            qw(tempdir);
use Math::RiceMath::Pauli ();
require Test2::V0;
Test2::V0->import();

# The FFI wrapper needs FFI::Platypus. Without it this file skips with the reason.
plan( skip_all => 'FFI::Platypus 2.00 is not installed' )
    if !eval { require FFI::Platypus; FFI::Platypus->VERSION('2.00'); 1 };
require Math::RiceMath::Pauli::FFI;

# Given each platform, when names are listed, then the filename matches it.
is( [ Math::RiceMath::Pauli::FFI::library_names('MSWin32') ],
    [qw(ricemath_pauli_capi.dll libricemath_pauli_capi.dll)],
    'MSWin32 names'
);
for my $case ( [ darwin => 'libricemath_pauli_capi.dylib' ],
    [ linux => 'libricemath_pauli_capi.so' ] )
{
    is( [ Math::RiceMath::Pauli::FFI::library_names( $case->[0] ) ],
        [ $case->[1] ],
        "$case->[0] name"
    );
}

# Given a missing RICEMATH_PAULI_LIB, when searching, then LibraryNotFound names it.
{
    local $ENV{RICEMATH_PAULI_LIB} = '/nonexistent/ricemath/lib.so';
    my $error = dies( sub { Math::RiceMath::Pauli::FFI::find_library() } );
    isa_ok( $error, ['Math::RiceMath::Pauli::Error::LibraryNotFound'] );
    like( "$error", qr/RICEMATH_PAULI_LIB/x,     'error names the variable' );
    like( "$error", qr/libricemath_pauli_capi/x, 'error names the library' );
    like(
        "$error",
        qr{https://github[.]com/ricemath/ricemath-pauli/releases}x,
        'missing override error names releases'
    );
}

# Given installed share files, when searching, then platform names and INC order apply.
{
    my $temp = tempdir( CLEANUP => 1 );
    my @inc  = map { File::Spec->catdir( $temp, $_ ) } qw(first second);
    for my $dir (@inc) {
        my $share = File::Spec->catdir( $dir, qw(auto share dist Math-RiceMath-Pauli) );
        make_path($share);
        for my $os (qw(linux darwin MSWin32)) {
            for my $name ( Math::RiceMath::Pauli::FFI::library_names($os) ) {
                open my $file, '>', File::Spec->catfile( $share, $name );
                close $file;
            }
        }
    }
    local @INC                           = ( @inc, @INC );
    local $ENV{RICEMATH_PAULI_LIB}       = q{};
    local $INC{'Alien/RiceMath.pm'}      = __FILE__;
    local *Alien::RiceMath::dynamic_libs = sub { return; };
    for my $os (qw(linux darwin MSWin32)) {
        my ($name) = Math::RiceMath::Pauli::FFI::library_names($os);
        my $expected
            = File::Spec->catfile( $inc[0], qw(auto share dist Math-RiceMath-Pauli), $name );
        is( Math::RiceMath::Pauli::FFI::find_library($os), $expected, "$os first share file" );
        {
            my $alien
                = File::Spec->catfile( $inc[1], qw(auto share dist Math-RiceMath-Pauli), $name );
            local *Alien::RiceMath::dynamic_libs = sub { return $alien; };
            is( Math::RiceMath::Pauli::FFI::find_library($os),
                $alien, 'Alien precedes share files' );
            local $ENV{RICEMATH_PAULI_LIB} = $expected;
            is( Math::RiceMath::Pauli::FFI::find_library($os), $expected, 'explicit file wins' );
        }
    }
}

# Given a made-up Alien::RiceMath, when searching, then only this module's library is taken.
{
    my $temp     = tempdir( CLEANUP => 1 );
    my ($name)   = Math::RiceMath::Pauli::FFI::library_names('linux');
    my $other    = File::Spec->catfile( $temp, 'libricemath_other_capi.so' );
    my $mine_dir = File::Spec->catdir( $temp, 'mine' );
    make_path($mine_dir);
    my $mine = File::Spec->catfile( $mine_dir, $name );
    for my $f ( $other, $mine ) { open my $fh, '>', $f; close $fh; }
    local $INC{'Alien/RiceMath.pm'} = __FILE__;
    {
        local *Alien::RiceMath::dynamic_libs = sub { return ( $other, $mine ); };
        is( Math::RiceMath::Pauli::FFI::alien_library( [$name] ),
            $mine, 'other module library listed first is skipped' );
    }
    {
        local *Alien::RiceMath::dynamic_libs = sub { return ($other); };
        is( Math::RiceMath::Pauli::FFI::alien_library( [$name] ),
            undef, 'only another module library: nothing returned' );
    }
    {
        local *Alien::RiceMath::dynamic_libs = sub { return ($other); };
        local *Alien::RiceMath::library_for  = sub { return $mine; };
        is( Math::RiceMath::Pauli::FFI::alien_library( [$name] ), $mine, 'library_for is used' );
    }
    {
        local *Alien::RiceMath::library_for = sub { return $other; };
        is( Math::RiceMath::Pauli::FFI::alien_library( [$name] ),
            undef, 'library_for cannot select another module' );
    }
    {
        local *Alien::RiceMath::library_for = sub { die "alien failed\n"; };
        is( Math::RiceMath::Pauli::FFI::alien_library( [$name] ),
            undef, 'dying library_for gives undef' );
    }
    {
        local *Alien::RiceMath::dynamic_libs = sub { die "alien failed\n"; };
        is( Math::RiceMath::Pauli::FFI::alien_library( [$name] ), undef,
            'dying Alien gives undef' );
    }
}

# Given perl/Makefile.PL, then Alien::RiceMath is a runtime prerequisite.
{
    my $path = -f 'Makefile.PL' ? 'Makefile.PL' : 'perl/Makefile.PL';
    open my $fh, '<', $path;
    my $source = do { local $/ = undef; <$fh> };
    close $fh;
    like( $source, qr/PREREQ_PM[^}]*Alien::RiceMath/x, 'Alien::RiceMath in PREREQ_PM' );
}

# Given a native library, when core functions run, then sizes and Pauli text agree.
my $lib = eval { Math::RiceMath::Pauli::FFI::find_library() };
if ($lib) {
    is( Math::RiceMath::Pauli::words(65), 2, 'words(65)' );
    my $pauli = Math::RiceMath::Pauli::parse_pauli( '+X', [0], [0] );
    is( Math::RiceMath::Pauli::write_pauli($pauli), '+X', 'Pauli text round trip' );
}
else {
    diag("no native library: live FFI calls skipped: $@");
}
done_testing();
1;
