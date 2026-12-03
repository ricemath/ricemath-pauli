package Math::RiceMath::Pauli::Test::Dist;

use 5.020;
use strict;
use warnings;
use autodie;

use Test2::V0;
use File::Find qw(find);
use File::Spec;
use FindBin               qw($RealBin);
use Math::RiceMath::Pauli ();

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
my @manifest = read_lines( File::Spec->catfile( $dist, 'MANIFEST' ) );
my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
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
my @cargo = read_lines( File::Spec->catfile( $dist, '..', 'Cargo.toml' ) );
my ($version) = map { /^version\s*=\s*"([^"]+)"/x ? $1 : () } @cargo;
ok( defined $version, 'Cargo.toml declares a version' );
is( $Math::RiceMath::Pauli::VERSION, $version, 'Perl and Rust versions agree' );
ok( Math::RiceMath::Pauli->can('VERSION'), 'module loads' );

done_testing;

1;
