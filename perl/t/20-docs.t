package main;
use 5.020;
use strict;
use warnings;
use autodie;
use File::Spec;
use File::Temp            ();
use FindBin               qw($RealBin);
use Math::RiceMath::Pauli ();
require Test2::V0;
Test2::V0->import();

sub read_text {
    my ($path) = @_;
    open my $handle, '<', $path;
    my $text = do { local $/ = undef; <$handle> };
    close $handle;
    return $text;
}

my $root = File::Spec->catdir( $RealBin, '..', '..' );
plan( skip_all => 'repository checkout required' )
    if !-e File::Spec->catfile( $root, '.git' );
my $doc_path = File::Spec->catfile( $root, 'docs', 'perl.md' );

# docs/perl.md lies outside perl/: without it (for example in an unpacked tarball) this file skips with the reason.
plan( skip_all => 'docs/perl.md is outside perl/ and is not installed' )
    if !-f $doc_path;
my $script = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );

# Given the document, when checked, then it exists and contains the checked example.
if ( !ok( -f $doc_path, 'Perl document exists' ) ) {
    done_testing();
    exit 1;
}
my $doc = read_text($doc_path);
my ($source) = $doc =~ /\#\#\#[ ]Example[ ]script.*?```perl\n(.*?)```/sx;
is( $source, read_text($script), 'document Perl block equals the example script' );
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ($expected) = $doc =~ /\Q$marker\E\s*```text\n(.*?)```/sx;
ok( defined $expected && length $expected, 'expected output block exists' );

# The examples call the native C library, so they skip with the reason when it is absent.
my $native = eval {
    require FFI::Platypus;
    require Math::RiceMath::Pauli::FFI;
    Math::RiceMath::Pauli::FFI::find_library();
    1;
} ? 1 : 0;
my $no_library
    = 'native C library not found: set RICEMATH_PAULI_LIB to the library file; build it from the capi/ crate (ricemath-pauli-capi) of the ricemath-pauli repository';

# Given the example, when run, then each output line equals the named document line.
subtest(
    'example script output' => sub {
        skip_all($no_library) if !$native;
        open my $child, '-|', $^X, '-I' . File::Spec->catdir( $root, 'perl', 'lib' ), $script;
        my @actual = <$child>;
        close $child;
        my @expected = split /(?<=\n)/x, $expected // q{};
        is( scalar @actual, scalar @expected, 'example output line count' );
        for my $i ( 0 .. $#expected ) {
            is( $actual[$i], $expected[$i],
                'example output line ' . ( $i + 1 ) . ' in docs/perl.md' );
        }
    }
);

# Given the exports, when the function index is read, then every public function links to its section.
my ($index) = $doc =~ /\n\#\#[ ]Functions\n(.*?)(?=\n\#\#\#[ ]|\z)/sx;
for my $name (@Math::RiceMath::Pauli::EXPORT_OK) {
    like( $index // q{}, qr/\[`\Q$name\E`\]\(\#\Q$name\E\)/x, "index links $name" );
    like( $doc,          qr/\n\#\#\#[ ]`\Q$name\E`\n/x,       "section for $name" );
}

# Given each page example, when its code runs, then the printed text equals the block after it.
subtest(
    'page examples' => sub {
        skip_all($no_library) if !$native;
        my $lib  = File::Spec->catdir( $root, 'perl', 'lib' );
        my $seen = 0;
        my $head = qr/<!--[ ]example:[ ](\S+)[ ]-->\n\n/x;
        my $perl = qr/```perl\n(.*?)```\n\n/sx;
        my $text = qr/```text\n(.*?)```/sx;
        while ( $doc =~ /$head$perl$text/gx ) {
            my ( $id, $code, $want ) = ( $1, $2, $3 );
            $seen++;
            my $file = File::Spec->catfile( File::Temp::tempdir( CLEANUP => 1 ), 'example.pl' );
            open my $out, '>', $file;
            print {$out} $code;
            close $out;
            open my $run, '-|', $^X, "-I$lib", $file;
            my $got = do { local $/ = undef; <$run> };
            close $run;
            is( $got, $want, "page example $id prints the block after it" );
        }
        ok( $seen >= 50, 'page has its examples' );
    }
);
done_testing();
1;
