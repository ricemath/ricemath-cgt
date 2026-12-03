package Math::RiceMath::Cgt;

use strict;
use warnings;

use Exporter qw(import);

use Math::RiceMath::Cgt::Error;
use Math::RiceMath::Cgt::Dyadic;

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(
    Math::RiceMath::Cgt::Error
    Math::RiceMath::Cgt::Dyadic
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
are listed in C<@EXPORT_OK>; no function is exported yet.

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0, at your option.

=cut
