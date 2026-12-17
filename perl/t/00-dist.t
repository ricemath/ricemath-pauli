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
my $build     = qr{Makefile|pm_to_blib|MANIFEST[.]bak|[.]tdy\z}x;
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
            return if $File::Find::name =~ m{/00-dist[.]t[.]tdy\z}x;
            return if $File::Find::name =~ m{/blib/}x;
            return if $File::Find::name =~ m{/00-dist[.]t[.]tdy\z}x;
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

# Given the repository, when the CPAN workflow is read, then publishing is tag-only and duplicate-safe.
my $workflow_path = File::Spec->catfile( $dist, '..', '.github', 'workflows', 'cpan.yml' );

# The workflow lives outside the dist, so this check runs only in a repository checkout.
my $git_path    = File::Spec->catfile( $dist, '..', '.git' );
my $in_checkout = -e $git_path || -f $git_path;
if ( !$in_checkout ) {
    pass('CPAN workflow check skipped outside a repository checkout');
}
elsif ( ok( -f $workflow_path, 'CPAN workflow exists' ) ) {
    open my $workflow_handle, '<', $workflow_path;
    my $workflow = do { local $/ = undef; <$workflow_handle> };
    close $workflow_handle;
    like( $workflow, qr/tags:\s*\[\"v\*\"/x,      'workflow includes v* tags' );
    like( $workflow, qr/perl-v\*/x,               'workflow includes perl-v* tags' );
    like( $workflow, qr/workflow_dispatch:/x,     'workflow supports manual runs' );
    like( $workflow, qr/environment:\s*cpan/x,    'publish uses cpan environment' );
    like( $workflow, qr/fastapi\.metacpan\.org/x, 'workflow checks MetaCPAN for duplicates' );
    like(
        $workflow,
        qr/github\.event_name\s*==\s*'push'\s*&&.*refs\/tags/sx,
        'publish is gated on tag pushes'
    );
}

done_testing();

1;
