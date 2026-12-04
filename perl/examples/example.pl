package main;
use 5.020;
use strict;
use warnings;
use Carp                  qw(croak);
use Math::RiceMath::Pauli qw(parse_pauli product write_pauli weight
    parse_tableau apply_h write_tableau);

my $x   = parse_pauli( '+X', [0], [0] );
my $z   = parse_pauli( '+Z', [0], [0] );
my $out = parse_pauli( '+I', [0], [0] );
product( $x, $z, $out );
print 'product ', write_pauli($out), "\n";
print 'weight ',  weight($out),      "\n";

my $tableau = parse_tableau( '+X,+Z', [ 0, 0, 0, 0 ], [0] );
apply_h( $tableau, 0 );
print 'tableau ', write_tableau($tableau), "\n";

my $ok = eval { apply_h( $tableau, 1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    croak $error if !ref $error || !$error->isa('Math::RiceMath::Pauli::Error::InvalidInput');
    print 'error ', $error->kind_name, ' field ', $error->field, ' position ', $error->position,
        "\n";
}
1;
