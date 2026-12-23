package Math::RiceMath::Rounding::Error;

use strict;
use warnings;

use overload
    q{""}    => sub { return $_[0]->message },
    fallback => 1;

our $VERSION = '0.0.0';

my %KIND_NAME = (
    1 => 'InvalidInput',
    2 => 'Length',
    3 => 'Overflow',
    4 => 'NullPointer',
    5 => 'Internal',
);

sub kind_names { return %KIND_NAME }

sub new {
    my ( $class, %arg ) = @_;
    return bless {%arg}, $class;
}

sub throw {
    my ( $class, %arg ) = @_;
    die $class->new(%arg);
}

sub status    { return $_[0]{status} }
sub kind      { return $_[0]{kind} }
sub kind_name { return $_[0]{kind_name} }
sub field     { return $_[0]{field} }
sub reason    { return $_[0]{reason} }
sub position  { return $_[0]{position} }

sub message {
    my ($self) = @_;
    return $self->{message} if defined $self->{message};
    my $field = defined $self->{field} && length $self->{field} ? " ($self->{field})" : q{};
    return "$self->{kind_name}$field: " . ( $self->{reason} // q{} );
}

for my $kind ( sort { $a <=> $b } keys %KIND_NAME ) {
    my $class = __PACKAGE__ . q{::} . $KIND_NAME{$kind};
    ## no critic (BuiltinFunctions::ProhibitStringyEval) -- declare a subclass per C kind
    eval "package $class; our \@ISA = ('" . __PACKAGE__ . "'); 1;" or die $@;
}

{

    package Math::RiceMath::Rounding::Error::LibraryNotFound;
    our @ISA = ('Math::RiceMath::Rounding::Error');
}

1;

__END__

=head1 NAME

Math::RiceMath::Rounding::Error - error classes of Math::RiceMath::Rounding

=head1 SYNOPSIS

    eval { Math::RiceMath::Rounding::round_decimals( 1, 2, 99, 0 ); 1 } or do {
        my $err = $@;
        print $err->kind_name, ' ', $err->field, "\n";
    };

=head1 DESCRIPTION

Each C status kind has one subclass: InvalidInput, Length, Overflow,
NullPointer and Internal.
The class LibraryNotFound reports a missing C library.
An error object stringifies to its message.

=head1 METHODS

=over

=item throw(%fields)

Dies with a new object of the class.

=item status, kind, kind_name, field, reason, position

The fields of the C detail. C<status> is the C status code.
C<field> is the argument name that the detail reports.
C<position> is undef when the C library gives no position.

=item message

The text that the object gives as a string.

=back

=head1 LICENSE

MIT OR Apache-2.0

=cut
