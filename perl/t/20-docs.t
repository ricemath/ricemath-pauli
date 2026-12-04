package main;
use 5.020;
use strict;
use warnings;
use autodie;
use File::Spec;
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

my $root     = File::Spec->catdir( $RealBin, '..', '..' );
my $doc_path = File::Spec->catfile( $root, 'docs', 'perl.md' );
my $script   = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );

# Given the document, when checked, then it exists and contains the checked example.
if ( !ok( -f $doc_path, 'Perl document exists' ) ) {
    done_testing();
    exit 1;
}
my $doc = read_text($doc_path);
my ($source) = $doc =~ /```perl\n(.*?)```/sx;
is( $source, read_text($script), 'document Perl block equals the example script' );
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ($expected) = $doc =~ /\Q$marker\E\s*```text\n(.*?)```/sx;
ok( defined $expected && length $expected, 'expected output block exists' );

# Given the example, when run, then each output line equals the named document line.
open my $child, '-|', $^X, '-I' . File::Spec->catdir( $root, 'perl', 'lib' ), $script;
my @actual = <$child>;
close $child;
my @expected = split /(?<=\n)/x, $expected // q{};
is( scalar @actual, scalar @expected, 'example output line count' );
for my $i ( 0 .. $#expected ) {
    is( $actual[$i], $expected[$i], 'example output line ' . ( $i + 1 ) . ' in docs/perl.md' );
}

# Given the exports, when the API table is read, then every public function is named.
my ($api) = $doc =~ /\n\#\#[ ]API\n(.*?)(?=\n\#\#[ ]|\z)/sx;
for my $name (@Math::RiceMath::Pauli::EXPORT_OK) {
    like( $api // q{}, qr/`\Q$name\E`/x, "API documents $name" );
}
done_testing();
1;
