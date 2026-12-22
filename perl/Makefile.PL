use 5.020;
use strict;
use warnings;

use ExtUtils::MakeMaker;

WriteMakefile(
    NAME             => 'Math::RiceMath::Pauli',
    VERSION_FROM     => 'lib/Math/RiceMath/Pauli.pm',
    ABSTRACT_FROM    => 'lib/Math/RiceMath/Pauli.pm',
    MIN_PERL_VERSION => '5.020',
    PREREQ_PM        => { 'FFI::Platypus' => '2.00', 'Alien::RiceMath' => 0 },
    TEST_REQUIRES    => { 'Test2::V0'     => 0 },
    LICENSE          => 'mit',
    AUTHOR           => 'Kevin J. Rice <info@ricemath.com>',
    META_MERGE       => {
        'meta-spec' => { version => 2 },
        license     => [qw(mit apache_2_0)],
        resources   => {
            homepage   => 'https://github.com/ricemath/ricemath-pauli/blob/HEAD/docs/perl.md',
            repository => {
                type => 'git',
                url  => 'https://github.com/ricemath/ricemath-pauli.git',
                web  => 'https://github.com/ricemath/ricemath-pauli',
            },
            bugtracker => { web => 'https://github.com/ricemath/ricemath-pauli/issues' },
        },
    },
);
