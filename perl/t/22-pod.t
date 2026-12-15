package main;
use 5.020;
use strict;
use warnings;
use autodie;
use Carp       qw(croak);
use File::Find qw(find);
use File::Spec;
use File::Temp qw(tempfile);
use FindBin    qw($RealBin);
use Pod::Checker;
use Math::RiceMath::Pauli ();
use Math::RiceMath::Pauli::FFI;
require Test2::V0;
Test2::V0->import();

sub read_text {
    my ($path) = @_;
    open my $handle, '<', $path;
    my $text = do { local $/ = undef; <$handle> };
    close $handle;
    return $text;
}

my $dist = File::Spec->rel2abs( File::Spec->catdir( $RealBin, '..' ) );
my $lib  = File::Spec->catdir( $dist, 'lib' );
my @modules;
find(
    {   no_chdir => 1,
        wanted   => sub {
            push @modules, $File::Find::name if -f $_ && /[.]pm\z/x;
            return;
        }
    },
    $lib
);

# Given every module, when Pod::Checker runs, then no errors or warnings occur.
ok( scalar @modules, 'distribution contains modules' );
for my $path ( sort @modules ) {
    my $diagnostics = q{};
    open my $output, '>', \$diagnostics;
    my $checker = Pod::Checker->new( -warnings => 2 );
    $checker->parse_from_file( $path, $output );
    close $output;
    is( $checker->num_errors,   0, "$path has no POD errors" );
    is( $checker->num_warnings, 0, "$path has no POD warnings" );
    diag($diagnostics) if $checker->num_errors || $checker->num_warnings;
}

my $module = read_text( File::Spec->catfile( $lib, 'Math', 'RiceMath', 'Pauli.pm' ) );
my ($pod) = $module =~ /\n__END__\n(.*)/sx;
$pod //= q{};

# Given the main POD, when headings are read, then the CPAN sections are in order.
my @required = (
    'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
    'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
    'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
    'COPYRIGHT AND LICENSE'
);
my @headings = $pod =~ /^=head1[ ]+(.+)$/mgx;
is( \@headings, \@required, 'all 13 CPAN sections occur in order' );
like( $pod, qr{https://justanyone[.]com}x, 'POD links to the author home page' );

# Given the exports, when FUNCTIONS is read, then each name has nonempty POD.
my ($functions) = $pod =~ /^=head1[ ]FUNCTIONS\n(.*?)(?=^=head1|\z)/msx;
for my $name (@Math::RiceMath::Pauli::EXPORT_OK) {
    my ($body) = ( $functions // q{} ) =~ /^=head2[ ]\Q$name\E\s*\n(.*?)(?=^=head[12]|\z)/msx;
    ok( defined $body && $body =~ /\S/x, "$name has a documented head2" );
}

# Given Changes, when read, then it names the module version without an optional v.
my $changes = File::Spec->catfile( $dist, 'Changes' );
if ( ok( -f $changes, 'Changes exists' ) ) {
    ( my $version = $Math::RiceMath::Pauli::VERSION ) =~ s/\Av//x;
    like(
        read_text($changes),
        qr/(?<![\d.])v?\Q$version\E(?![\d.])/x,
        'Changes mentions the current version'
    );
}

# Given SYNOPSIS, when extracted, then it is a complete program with real calls.
my ($synopsis) = $pod                 =~ /^=head1[ ]SYNOPSIS\n(.*?)(?=^=head1|\z)/msx;
my ($code)     = ( $synopsis // q{} ) =~ /((?:^[ ]{4}[^\n]*\n)+)/mx;
$code //= q{};
$code =~ s/^[ ]{4}//mgx;
like( $code, qr/use[ ]strict;/x,                      'SYNOPSIS enables strict' );
like( $code, qr/use[ ]warnings;/x,                    'SYNOPSIS enables warnings' );
like( $code, qr/use[ ]Math::RiceMath::Pauli[ ]qw\(/x, 'SYNOPSIS imports functions' );
unlike(
    $code,
    qr/\$VERSION|\$Math::RiceMath::Pauli::VERSION/x,
    'SYNOPSIS demonstrates calculations rather than VERSION'
);
my @calls = grep { $code =~ /\b\Q$_\E\s*\(/x } @Math::RiceMath::Pauli::EXPORT_OK;
ok( scalar @calls >= 2, 'SYNOPSIS calls representative functions' );

# Given a native library, when the extracted program runs, then it prints results.
my $native       = eval { Math::RiceMath::Pauli::FFI::find_library() };
my $lookup_error = $@;
SKIP: {
    skip( 'native C library is not installed on this machine', 3 )
        if !$native
        && !length( $ENV{RICEMATH_PAULI_LIB} // q{} )
        && ref $lookup_error
        && $lookup_error->isa('Math::RiceMath::Pauli::Error::LibraryNotFound');
    ok( defined $native, 'native library is available for SYNOPSIS' ) or diag("$lookup_error");
    my ( $script, $path ) = tempfile( SUFFIX => '.pl', UNLINK => 1 );
    print {$script} $code;
    close $script;
    local $SIG{ALRM} = sub { croak 'SYNOPSIS exceeded 20 seconds'; };
    alarm 20;
    open my $child, '-|', $^X, '-I' . $lib, $path;
    my $actual  = do { local $/ = undef; <$child> };
    my $success = eval { close $child };
    alarm 0;
    ok( $success, 'extracted SYNOPSIS exits successfully' );
    diag($@) if !$success;
    is( $actual, "+XZI\n2\n", 'SYNOPSIS prints the documented concrete results' );
}

done_testing();
1;
