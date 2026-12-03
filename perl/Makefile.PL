use 5.020;
use strict;
use warnings;

use ExtUtils::MakeMaker;

WriteMakefile(
    NAME             => 'Math::RiceMath::Pauli',
    VERSION_FROM     => 'lib/Math/RiceMath/Pauli.pm',
    ABSTRACT_FROM    => 'lib/Math/RiceMath/Pauli.pm',
    MIN_PERL_VERSION => '5.020',
    PREREQ_PM        => { 'FFI::Platypus' => '2.00' },
    TEST_REQUIRES    => { 'Test2::V0'     => 0 },
    LICENSE          => 'mit',
    META_ADD         => { license => [qw(mit apache_2_0)] },
);
