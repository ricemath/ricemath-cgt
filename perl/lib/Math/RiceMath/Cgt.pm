package Math::RiceMath::Cgt;

use strict;
use warnings;

use Exporter qw(import);

use Math::RiceMath::Cgt::Error;
use Math::RiceMath::Cgt::Dyadic;
use Math::RiceMath::Cgt::Hackenbush qw(blue_red_string_value green_tree_value green_graph_value);

use Math::RiceMath::Cgt::Nim      qw(nim_product nim_square nim_power nim_inverse);
use Math::RiceMath::Cgt::Nimfield qw(
    nim_sqrt nim_trace nim_order nim_discrete_log nim_is_primitive
    nim_product_128 nim_square_128 nim_power_128 nim_inverse_128
);
use Math::RiceMath::Cgt::Nimpos qw(
    nim_winning_move misere_nim_is_p_position moore_nim_is_p_position
    staircase_nim_winning_move lasker_nim_grundy lasker_nim_is_p_position
);
use Math::RiceMath::Cgt::Octal       qw(octal_grundy octal_period hex_grundy);
use Math::RiceMath::Cgt::Subtraction qw(subtraction_grundy subtraction_period);
use Math::RiceMath::Cgt::Surreal     qw(
    birthday simplest_between sign_expansion from_sign_expansion canonical_options
);
use Math::RiceMath::Cgt::Thermograph qw(thermograph_of_number thermograph);
use Math::RiceMath::Cgt::Wythoff     qw(wythoff_pair is_wythoff_p_position wythoff_winning_move);

our $VERSION   = 'v0.1.1';
our @EXPORT_OK = qw(
    Math::RiceMath::Cgt::Error
    Math::RiceMath::Cgt::Dyadic
    blue_red_string_value green_tree_value green_graph_value
    nim_product nim_square nim_power nim_inverse
    nim_sqrt nim_trace nim_order nim_discrete_log nim_is_primitive
    nim_product_128 nim_square_128 nim_power_128 nim_inverse_128
    nim_winning_move misere_nim_is_p_position moore_nim_is_p_position
    staircase_nim_winning_move lasker_nim_grundy lasker_nim_is_p_position
    octal_grundy octal_period hex_grundy
    subtraction_grundy subtraction_period
    birthday simplest_between sign_expansion from_sign_expansion canonical_options
    thermograph_of_number thermograph
    wythoff_pair is_wythoff_p_position wythoff_winning_move
);

1;

__END__

=head1 NAME

Math::RiceMath::Cgt - Exact combinatorial game theory in pure Perl

=head1 SYNOPSIS

    use Math::RiceMath::Cgt ();

=head1 DESCRIPTION

This distribution provides the foundation for a pure-Perl port of the
RiceMath combinatorial game theory API. It requires Perl 5.20 or newer
and has no runtime dependency outside the Perl core.

It loads L<Math::RiceMath::Cgt::Error> (the error classes) and
L<Math::RiceMath::Cgt::Dyadic> (exact dyadic rationals). Their package names
are listed in C<@EXPORT_OK>. It also loads L<Math::RiceMath::Cgt::Hackenbush>.

=head1 FUNCTIONS

=head2 blue_red_string_value( $blue )

Exact dyadic value of boolean edges from ground upward (true is blue).

=head2 green_tree_value( $parent )

Nimber of a green tree given parent indices, starting with vertex 1.

=head2 green_graph_value( $edges )

Nimber of a green undirected graph given pairs of vertex labels; 0 is ground.

These functions accept array references and may be imported individually. See
L<Math::RiceMath::Cgt::Hackenbush> for limits and error classes.

=head2 nim_product( $a, $b ), nim_square( $a ), nim_power( $a, $e ), nim_inverse( $a )

Nimber arithmetic below 2**64. See L<Math::RiceMath::Cgt::Nim>.

=head2 nim_sqrt( $a ), nim_trace( $a ), nim_order( $a ), nim_discrete_log( $base, $a ), nim_is_primitive( $a )

Nimber field functions below 2**64. See L<Math::RiceMath::Cgt::Nimfield>.

=head2 nim_product_128( $a, $b ), nim_square_128( $a ), nim_power_128( $a, $e ), nim_inverse_128( $a )

Nimber arithmetic below 2**128. See L<Math::RiceMath::Cgt::Nimfield>.

=head2 nim_winning_move( $heaps ), misere_nim_is_p_position( $heaps ), moore_nim_is_p_position( $heaps, $k )

Positions of nim, misere nim and Moore's Nim_k. See L<Math::RiceMath::Cgt::Nimpos>.

=head2 staircase_nim_winning_move( $coins ), lasker_nim_grundy( $n ), lasker_nim_is_p_position( $heaps )

Staircase nim and Lasker's nim. See L<Math::RiceMath::Cgt::Nimpos>.

=head2 octal_grundy( $code, $out ), octal_period( $code, $out ), hex_grundy( $code, $out )

Grundy values and periods of octal and hexadecimal games. See L<Math::RiceMath::Cgt::Octal>.

=head2 subtraction_grundy( $set, $out ), subtraction_period( $set )

Grundy values and period of subtraction games. See L<Math::RiceMath::Cgt::Subtraction>.

=head2 birthday( $x ), simplest_between( $lo, $hi ), sign_expansion( $x, $out )

Surreal numbers with a finite birthday. See L<Math::RiceMath::Cgt::Surreal>.

=head2 from_sign_expansion( $signs ), canonical_options( $x )

Surreal numbers from signs, and canonical options. See L<Math::RiceMath::Cgt::Surreal>.

=head2 thermograph_of_number( $x ), thermograph( $left, $right )

Thermographs of numbers and of games. See L<Math::RiceMath::Cgt::Thermograph>.

=head2 wythoff_pair( $k ), is_wythoff_p_position( $a, $b ), wythoff_winning_move( $a, $b )

P-positions and winning moves of Wythoff's game. See L<Math::RiceMath::Cgt::Wythoff>.

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0, at your option.

=cut
