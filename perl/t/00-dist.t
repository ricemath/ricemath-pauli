package main;

use 5.020;
use strict;
use warnings;
use autodie;

use File::Find qw(find);
use File::Spec;
use FindBin               qw($RealBin);
use Math::RiceMath::Pauli ();
use version               ();

# Load test tools at run time so perl -c also works without Test2::V0.
require Test2::V0;
Test2::V0->import();

my $dist = File::Spec->catdir( $RealBin, '..' );

sub read_lines {
    my ($path) = @_;
    open my $handle, '<', $path;
    my @lines = <$handle>;
    close $handle;
    chomp @lines;
    return @lines;
}

# Given the dist, when its manifest is read, then it lists exactly the files present.
my $generated = qr{META[.](?:yml|json)|MYMETA[.][^/]+}x;
my $build     = qr{Makefile|pm_to_blib|MANIFEST[.]bak}x;
my @manifest;
for my $line ( read_lines( File::Spec->catfile( $dist, 'MANIFEST' ) ) ) {
    my ($path) = split /\s+/x, $line, 2;
    next if !defined $path || $path eq q{} || $path =~ m{\A$generated\z}x;
    push @manifest, $path;
}
my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            return if $File::Find::name =~ m{/(?:$generated|$build)\z}x;
            return if $File::Find::name =~ m{/blib/}x;
            push @files, File::Spec->abs2rel( $File::Find::name, $dist );
            return;
        },
    },
    $dist
);
is( [ sort @manifest ], [ sort @files ], 'MANIFEST lists every dist file exactly once' );
for my $file (@manifest) {
    ok( -f File::Spec->catfile( $dist, $file ), "manifest file exists: $file" );
}

# Given Cargo.toml, when the module loads, then the distribution versions agree.
my $cargo_path = File::Spec->catfile( $dist, '..', 'Cargo.toml' );
if ( -f $cargo_path ) {
    my @cargo = read_lines($cargo_path);
    my ($version) = map { /^version\s*=\s*"([^"]+)"/x ? $1 : () } @cargo;
    ok( defined $version, 'Cargo.toml declares a version' );
    ( my $perl_version = $Math::RiceMath::Pauli::VERSION ) =~ s/\Av//x;
    is( $perl_version, $version, 'Perl and Rust versions agree' );
}
ok( version::is_strict($Math::RiceMath::Pauli::VERSION), 'VERSION is strict' );
ok( Math::RiceMath::Pauli->can('VERSION'),               'module loads' );

done_testing();

1;
