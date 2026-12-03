package Math::RiceMath::Cgt::Error;    ## no critic (Modules::ProhibitMultiplePackages)

use strict;
use warnings;

use overload
    q{""}    => \&to_string,
    q{bool}  => sub { return 1 },
    fallback => 1;

our $VERSION = '0.1.0';

sub new {
    my ( $class, %arg ) = @_;
    return bless {%arg}, $class;
}

sub throw {
    my ( $class, %arg ) = @_;
    die $class->new(%arg);    ## no critic (ErrorHandling::RequireCarping)
}

sub kind    { return $_[0]->{kind} }
sub message { return $_[0]->{message} }
sub to_string { return $_[0]->{message} }

package Math::RiceMath::Cgt::Error::InvalidInput;

use strict;
use warnings;

our @ISA = ('Math::RiceMath::Cgt::Error');    ## no critic (ProhibitExplicitISA)

sub new {
    my ( $class, %arg ) = @_;
    my ( $name, $reason ) = @arg{qw(name reason)};
    return bless {
        kind    => 'InvalidInput',
        name    => $name,
        reason  => $reason,
        message => "invalid input $name: $reason",
    }, $class;
}

sub name   { return $_[0]->{name} }
sub reason { return $_[0]->{reason} }

package Math::RiceMath::Cgt::Error::NoValue;

use strict;
use warnings;

our @ISA = ('Math::RiceMath::Cgt::Error');    ## no critic (ProhibitExplicitISA)

sub new {
    my ( $class, %arg ) = @_;
    return bless {
        kind    => 'NoValue',
        reason  => $arg{reason},
        message => "no value: $arg{reason}",
    }, $class;
}

sub reason { return $_[0]->{reason} }

1;

__END__

=head1 NAME

Math::RiceMath::Cgt::Error - Error classes of the Cgt functions

=head1 SYNOPSIS

    Math::RiceMath::Cgt::Error::InvalidInput->throw(
        name => 'exp', reason => 'too large' );

=head1 DESCRIPTION

The base class has one subclass for each variant of the Rust C<Error>:
C<InvalidInput> (fields C<name> and C<reason>) and C<NoValue> (field
C<reason>). An object stringifies to the Rust C<Display> text, for example
C<invalid input exp: too large> or C<no value: reason>.

=head1 METHODS

=head2 throw

Class method. Builds the error and dies with it.

=head2 kind

The variant name.

=head2 message

The C<Display> text.

=head2 to_string

Same as C<message>.

=head1 LICENSE

Licensed under MIT OR Apache-2.0, at your option.

=cut
