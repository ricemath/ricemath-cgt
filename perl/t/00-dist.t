#!/usr/bin/env perl

use strict;
use warnings;

use Carp qw(croak);

use Cwd        qw(abs_path);
use English    qw(-no_match_vars);
use File::Find qw(find);
use File::Spec;
use FindBin       qw($Bin);
use File::Compare qw(compare);

# Load at runtime so perl -c also works without the optional test dependency.
require Test2::V0;
Test2::V0->import;

my $dist          = abs_path( File::Spec->catdir( $Bin, q{..} ) );
my $manifest_path = File::Spec->catfile( $dist, q{MANIFEST} );
open my $manifest_file, q{<}, $manifest_path or croak "Cannot open MANIFEST: $OS_ERROR";
my @manifest = <$manifest_file>;
close $manifest_file or croak "Cannot close MANIFEST: $OS_ERROR";
chomp @manifest;
s/ \s+ .* \z //xms for @manifest;

# MakeMaker adds metadata to archives and build products during make test.
my $generated = qr{\A (?: META\.(?:yml|json) | MYMETA\.(?:yml|json) ) \z}xms;
@manifest = grep { $_ !~ $generated } @manifest;

my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            if ( -f $File::Find::name ) {
                my $rel = join q{/},
                    File::Spec->splitdir( File::Spec->abs2rel( $File::Find::name, $dist ) );
                return if $rel =~ $generated;
                return if $rel =~ m{\A (?: blib/ | Makefile(?:\.old)? \z | pm_to_blib \z )}xms;
                push @files, $rel;
            }
            return;
        },
    },
    $dist
);

is( [ sort @manifest ], [ sort @files ], q{MANIFEST lists every distribution file exactly once} );
for my $file (@manifest) {
    ok( -f File::Spec->catfile( $dist, $file ), "MANIFEST entry exists: $file" );
}

my $cargo_path = File::Spec->catfile( $dist, q{..}, q{Cargo.toml} );
require Math::RiceMath::Cgt;
require version;

# Given the release version, when parsed, then it uses strict CPAN syntax.
ok( version::is_strict($Math::RiceMath::Cgt::VERSION), q{strict CPAN version} );
is( $Math::RiceMath::Cgt::VERSION, q{v0.1.1}, q{release version} );
for my $file (qw(Changes LICENSE README.md)) {
    ok( -f File::Spec->catfile( $dist, $file ), "standalone release includes $file" );
}
if ( -f $cargo_path ) {
    open my $cargo_file, q{<}, $cargo_path or croak "Cannot open Cargo.toml: $OS_ERROR";
    my $version;
    while ( my $line = <$cargo_file> ) {
        if ( $line =~ /\A version \s* = \s* " ([^"]+) " /xms ) {
            $version = $1;
            last;
        }
    }
    close $cargo_file or croak "Cannot close Cargo.toml: $OS_ERROR";
    ok( defined $version, q{Cargo.toml declares a version} );
    is( version->parse($Math::RiceMath::Cgt::VERSION),
        version->parse("v$version"),
        q{Perl and Cargo versions agree}
    );
}

# Given bundled fixtures, when in a checkout, then each matches its generated source.
for my $file (qw(exact.tsv green_graph.tsv hex_games.tsv nim128.tsv nim_log.tsv nim_variants.tsv)) {
    my $source = File::Spec->catfile( $dist, q{..}, q{tests},
        $file eq q{exact.tsv} ? q{fixtures} : q{data}, $file );
    next if !-d File::Spec->catdir( $dist, q{..}, q{tests}, q{fixtures} );
    is( compare( File::Spec->catfile( $Bin, q{fixtures}, $file ), $source ),
        0, "bundled fixture equals source: $file" );
}
is( \@Math::RiceMath::Cgt::EXPORT_OK,
    [   qw(Math::RiceMath::Cgt::Error Math::RiceMath::Cgt::Dyadic
            blue_red_string_value green_tree_value green_graph_value
            nim_product nim_square nim_power nim_inverse nim_sqrt nim_trace nim_order
            nim_discrete_log nim_is_primitive nim_product_128 nim_square_128 nim_power_128
            nim_inverse_128 nim_winning_move misere_nim_is_p_position
            moore_nim_is_p_position staircase_nim_winning_move lasker_nim_grundy
            lasker_nim_is_p_position octal_grundy octal_period hex_grundy
            subtraction_grundy subtraction_period birthday simplest_between
            sign_expansion from_sign_expansion canonical_options
            thermograph_of_number thermograph wythoff_pair is_wythoff_p_position
            wythoff_winning_move)
    ],
    q{EXPORT_OK names the loaded modules}
);
done_testing();
