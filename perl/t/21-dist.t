package main;
use 5.020;
use strict;
use warnings;
use autodie;
use Carp       qw(croak);
use File::Copy qw(copy);
use File::Path qw(make_path);
use File::Spec;
use File::Temp qw(tempdir);
use FindBin    qw($RealBin);
use JSON::PP   qw(decode_json);
require Test2::V0;
Test2::V0->import();

plan( skip_all => 'repository checkout required' )
    if !-e File::Spec->catfile( $RealBin, '..', '..', '.git' );
my ($make) = grep { -f $_ && -x _ }
    map { File::Spec->catfile( $_, 'make' ) } File::Spec->path();
plan( skip_all => 'make is not available on PATH' ) if !$make;

my $dist = File::Spec->catdir( $RealBin, '..' );
my $temp = tempdir( CLEANUP => 1 );
open my $manifest, '<', File::Spec->catfile( $dist, 'MANIFEST' );
my @files = <$manifest>;
close $manifest;
chomp @files;

# Given the manifest, when packaging, then the example and both new tests are included.
for my $required (
    qw(examples/example.pl t/20-docs.t t/21-dist.t t/01-smoke.t Changes LICENSE README.md))
{
    ok( scalar( grep { $_ eq $required } @files ), "MANIFEST includes $required" );
}
for my $file (@files) {
    my ( $volume, $directory ) = File::Spec->splitpath( File::Spec->catfile( $temp, $file ) );
    make_path( File::Spec->catpath( $volume, $directory, q{} ) );
    copy( File::Spec->catfile( $dist, $file ), File::Spec->catfile( $temp, $file ) )
        or croak "cannot copy $file: $!";
}

# Given a copy outside the tree, when MakeMaker runs, then distcheck and dist succeed.
chdir $temp;
local $SIG{ALRM} = sub { croak 'distribution check exceeded 50 seconds'; };
alarm 50;
for my $command ( [ $^X, 'Makefile.PL' ], [ $make, 'distcheck' ], [ $make, 'dist' ] ) {
    open my $child, '-|', @{$command};
    my @output  = <$child>;
    my $success = close $child;
    ok( $success, join q{ }, @{$command} );
    diag(@output) if !$success;
}
alarm 0;

# Given the dist, when metadata is generated, then Alien is a runtime prerequisite.
open my $metadata, '<', 'MYMETA.json';
my $json = do { local $/ = undef; <$metadata> };
close $metadata;
my $prereqs = decode_json($json)->{prereqs}{runtime}{requires};
ok( exists $prereqs->{'Alien::RiceMath'}, 'generated metadata requires Alien::RiceMath' );
my @archives = glob 'Math-RiceMath-Pauli-v0.1.2.tar.gz';
is( scalar @archives, 1, 'one distribution tarball was made outside the tree' );
ok( -s $archives[0], 'distribution tarball is nonempty' ) if @archives;
chdir $dist;
done_testing();
1;
