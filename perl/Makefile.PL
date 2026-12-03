use strict;
use warnings;

use ExtUtils::MakeMaker qw(WriteMakefile);

WriteMakefile(
    NAME             => 'Math::RiceMath::Cgt',
    VERSION_FROM     => 'lib/Math/RiceMath/Cgt.pm',
    ABSTRACT_FROM    => 'lib/Math/RiceMath/Cgt.pm',
    MIN_PERL_VERSION => '5.020',
    TEST_REQUIRES    => { 'Test2::V0' => 0 },
    LICENSE          => 'mit',
    META_MERGE       => { license => [qw(mit apache_2_0)] },
);
