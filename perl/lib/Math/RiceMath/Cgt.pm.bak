package Math::RiceMath::Cgt;

use strict;
use warnings;

use Exporter qw(import);

use Math::RiceMath::Cgt::Error;
use Math::RiceMath::Cgt::Dyadic;
use Math::RiceMath::Cgt::Hackenbush qw(blue_red_string_value green_tree_value green_graph_value);

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(
    Math::RiceMath::Cgt::Error
    Math::RiceMath::Cgt::Dyadic
    blue_red_string_value green_tree_value green_graph_value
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

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0, at your option.

=cut
