package Math::RiceMath::Pauli::Error;
use 5.020;
use strict;
use warnings;
use overload q{""} => sub { return $_[0]->{message}; }, fallback => 1;
my @kinds
    = qw(Ok InvalidInput SizeMismatch NotSymplectic Parse BufferTooSmall NullPointer Panic UnknownError LibraryNotFound);

sub throw {
    my ( $class, %fields ) = @_;
    ## no critic (ErrorHandling::RequireCarping) -- Throw a structured exception object.
    die bless \%fields, $class;
}

sub from_detail {
    my ( $class, $d, $kind_name ) = @_;
    my $status = $d->code;
    my ( $field, $reason ) = map { ( split /\0/x, $_, 2 )[0] // q{} } ( $d->field, $d->reason );
    my %fields = (
        status    => $status,
        kind      => $status & 255,
        kind_name => $kind_name,
        field     => $field,
        reason    => $reason,
        position  => ( $status >> 8 ) ? ( $status >> 8 ) - 1 : undef
    );
    my $bit = 1;
    for my $name (qw(expected found index expected_value found_value)) {
        $fields{$name} = $d->$name if $d->set & $bit;
        $bit *= 2;
    }
    $fields{message} = "$kind_name: $fields{field}: $fields{reason}";
    my $target = __PACKAGE__ . '::' . $kinds[ $status & 255 ];
    return $target->throw(%fields);
}
{
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-driven accessors and subclasses.
    no strict 'refs';
    for my $name (
        qw(status kind kind_name field reason position expected found index expected_value found_value)
        )
    {
        *{$name} = sub { return $_[0]->{$name}; };
    }
    for my $kind (@kinds) { @{ __PACKAGE__ . "::${kind}::ISA" } = (__PACKAGE__); }
}
1;
__END__
=head1 NAME

Math::RiceMath::Pauli::Error - Structured C errors

=head1 DESCRIPTION

Errors stringify to a message. Accessors are status, kind, kind_name, field,
reason and position (zero based C argument, or undef). Only numbers marked by
C detail set bits are present: expected, found, index, expected_value, found_value.
throw raises an instance. Each C kind has a CamelCase subclass; LibraryNotFound
reports loader failure. Callback exceptions are rethrown unchanged.

=head1 LICENSE

MIT OR Apache-2.0. Copyright Kevin J. Rice.

=cut
