#!/usr/bin/env perl

use strict;
use warnings;

use Carp qw(croak);

use Cwd        qw(abs_path getcwd);
use English    qw(-no_match_vars);
use File::Copy qw(copy);
use File::Find qw(find);
use File::Path qw(make_path);
use File::Spec;
use File::Temp qw(tempdir);
use FindBin    qw($Bin);

# Load at runtime so perl -c also works without the optional test dependency.
require Test2::V0;
Test2::V0->import;

my $dist = abs_path( File::Spec->catdir( $Bin, q{..} ) );

plan( skip_all => 'repository checkout required' )
    if !-f File::Spec->catfile( $dist, q{..}, q{perl}, q{Makefile.PL} );

# Run a command in a directory; return its exit status and its combined output.
sub run_in {
    my ( $dir, @command ) = @_;
    my $here = getcwd();
    chdir $dir or croak "Cannot enter $dir: $OS_ERROR";
    my $pid = open my $pipe, q{-|}, q{sh}, q{-c}, q{exec "$@" 2>&1}, q{sh}, @command
        or croak "Cannot run $command[0]: $OS_ERROR";
    my $output = do { local $INPUT_RECORD_SEPARATOR = undef; <$pipe> };
    close $pipe;
    my $status = $CHILD_ERROR;
    chdir $here or croak "Cannot return to $here: $OS_ERROR";
    return ( $status, $output // q{}, $pid );
}

my $make = $ENV{MAKE} // q{make};
my ($probe) = run_in( $dist, $make, q{--version} );
if ( $probe != 0 ) {
    skip_all(qq{$make is not available});
}

# Copy the dist to a temporary directory outside the tree; the directory is removed at exit.
my $tmp  = tempdir( CLEANUP => 1 );
my $copy = File::Spec->catdir( $tmp, q{dist} );
find(
    {   no_chdir => 1,
        wanted   => sub {
            my $rel = File::Spec->abs2rel( $File::Find::name, $dist );
            my $to  = File::Spec->catfile( $copy, $rel );
            if ( -d $File::Find::name ) {
                make_path($to);
            }
            else {
                copy( $File::Find::name, $to ) or croak "Cannot copy $rel: $OS_ERROR";
            }
            return;
        },
    },
    $dist
);

my ( $status, $output ) = run_in( $copy, $EXECUTABLE_NAME, q{Makefile.PL} );
is( $status, 0, q{perl Makefile.PL works} ) or diag($output);

( $status, $output ) = run_in( $copy, $make, q{distcheck} );
is( $status, 0, q{make distcheck exits 0} ) or diag($output);
unlike( $output, qr{Not\ in\ MANIFEST|No\ such\ file}xms, q{distcheck finds no mismatch} )
    or diag($output);

( $status, $output ) = run_in( $copy, $make, q{dist} );
is( $status, 0, q{make dist works} ) or diag($output);
ok( -f File::Spec->catfile( $copy, q{Math-RiceMath-Cgt-v0.1.1.tar.gz} ),
    q{archive has the strict release version} );
my @tarballs = glob File::Spec->catfile( $copy, q{Math-RiceMath-Cgt-*.tar.gz} );
is( scalar @tarballs, 1, q{make dist wrote one tarball} );

done_testing();
